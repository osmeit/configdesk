use hbb_common::{bail, config, lazy_static, log, ResultType};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::PathBuf,
    sync::Mutex,
    time::Duration,
};

pub const DEFAULT_MANIFEST_URL: &str =
    "https://github.com/osmeit/configdesk/releases/download/latest/latest.json";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ArtifactEntry {
    pub url: String,
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReleaseManifest {
    pub version: String,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub release_url: String,
    #[serde(default)]
    pub windows_x64: Option<ArtifactEntry>,
    #[serde(default)]
    pub linux_x64: Option<ArtifactEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateStatus {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub download_url: String,
    pub sha256: String,
    pub size: u64,
    pub release_url: String,
    pub published_at: String,
    pub checking: bool,
    pub updating: bool,
    pub progress_pct: u8,
    pub status_message: String,
    pub error: String,
}

impl UpdateStatus {
    fn initial() -> Self {
        Self {
            current_version: crate::common::get_configdesk_version().to_owned(),
            latest_version: String::new(),
            has_update: false,
            download_url: String::new(),
            sha256: String::new(),
            size: 0,
            release_url: String::new(),
            published_at: String::new(),
            checking: false,
            updating: false,
            progress_pct: 0,
            status_message: String::new(),
            error: String::new(),
        }
    }
}

lazy_static::lazy_static! {
    static ref UPDATE_STATE: Mutex<UpdateStatus> = Mutex::new(UpdateStatus::initial());
}

pub fn manifest_url() -> &'static str {
    option_env!("CONFIGDESK_UPDATE_MANIFEST_URL")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_MANIFEST_URL)
}

pub fn parse_version_parts(raw: &str) -> Option<[u32; 4]> {
    let trimmed = raw
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()?
        .trim();
    if trimmed.is_empty() {
        return None;
    }
    let parts: Vec<&str> = trimmed.split('.').collect();
    if !(3..=4).contains(&parts.len()) {
        return None;
    }
    let mut out = [0u32; 4];
    for (idx, seg) in parts.iter().enumerate() {
        if seg.is_empty() || !seg.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        out[idx] = seg.parse::<u32>().ok()?;
    }
    Some(out)
}

pub fn is_newer_version(remote: &str, local: &str) -> bool {
    match (parse_version_parts(remote), parse_version_parts(local)) {
        (Some(r), Some(l)) => r > l,
        _ => false,
    }
}

pub fn validate_download_url(raw: &str) -> ResultType<()> {
    let parsed = url::Url::parse(raw.trim())?;
    if parsed.scheme() != "https" {
        bail!("Aktualizacja odrzucona: adres musi używać HTTPS ({raw})");
    }
    if !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
        || crate::common::url_has_explicit_port(raw)
    {
        bail!("Aktualizacja odrzucona: niedozwolone dane logowania lub port w URL");
    }
    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    let manifest_host = url::Url::parse(manifest_url())
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
        .unwrap_or_default();
    let allowed = matches!(
        host.as_str(),
        "github.com" | "objects.githubusercontent.com" | "release-assets.githubusercontent.com"
    ) || (!manifest_host.is_empty() && host == manifest_host);
    if !allowed {
        bail!("Aktualizacja odrzucona: nieznany host pobierania ({host})");
    }
    Ok(())
}

fn select_platform_artifact(manifest: &ReleaseManifest) -> Option<&ArtifactEntry> {
    #[cfg(target_os = "windows")]
    {
        manifest.windows_x64.as_ref()
    }
    #[cfg(target_os = "linux")]
    {
        manifest.linux_x64.as_ref()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = manifest;
        None
    }
}

fn build_http_client(timeout: Duration) -> ResultType<reqwest::blocking::Client> {
    let ua = format!("ConfigDesk/{}", crate::common::get_configdesk_version());
    Ok(reqwest::blocking::Client::builder()
        .timeout(timeout)
        .user_agent(ua)
        .build()?)
}

pub fn status_json() -> String {
    let guard = UPDATE_STATE.lock().unwrap();
    serde_json::to_string(&*guard).unwrap_or_else(|_| "{}".to_owned())
}

pub fn latest_available_version() -> String {
    let guard = UPDATE_STATE.lock().unwrap();
    if guard.has_update {
        guard.latest_version.clone()
    } else {
        String::new()
    }
}

pub fn check_now_sync() -> ResultType<UpdateStatus> {
    {
        let mut guard = UPDATE_STATE.lock().unwrap();
        if guard.checking {
            return Ok(guard.clone());
        }
        guard.current_version = crate::common::get_configdesk_version().to_owned();
        guard.checking = true;
        guard.error.clear();
        if !guard.updating {
            guard.status_message = "Sprawdzanie dostępnych aktualizacji...".to_owned();
        }
    }

    let result: ResultType<UpdateStatus> = (|| {
        let client = build_http_client(Duration::from_secs(15))?;
        let resp = client.get(manifest_url()).send()?.error_for_status()?;
        let manifest: ReleaseManifest = resp.json()?;
        let current = crate::common::get_configdesk_version().to_owned();
        let artifact = select_platform_artifact(&manifest);
        let has_update = artifact.is_some() && is_newer_version(&manifest.version, &current);

        let (download_url, sha256, size) = match artifact {
            Some(a) => (a.url.clone(), a.sha256.clone(), a.size),
            None => (String::new(), String::new(), 0),
        };

        let mut guard = UPDATE_STATE.lock().unwrap();
        guard.current_version = current;
        guard.latest_version = manifest.version.trim().to_owned();
        guard.has_update = has_update;
        guard.download_url = download_url;
        guard.sha256 = sha256;
        guard.size = size;
        guard.release_url = manifest.release_url;
        guard.published_at = manifest.published_at;
        guard.checking = false;
        guard.error.clear();
        if !guard.updating {
            guard.status_message = if has_update {
                format!("Dostępna nowa wersja {}", guard.latest_version)
            } else {
                "Masz najnowszą wersję".to_owned()
            };
        }
        Ok(guard.clone())
    })();

    if let Err(ref err) = result {
        let mut guard = UPDATE_STATE.lock().unwrap();
        guard.checking = false;
        guard.error = format!("Nie udało się sprawdzić aktualizacji: {err}");
        if !guard.updating {
            guard.status_message.clear();
        }
    }
    result
}

pub fn spawn_check_now() {
    std::thread::spawn(|| {
        if let Err(err) = check_now_sync() {
            log::debug!("[configdesk-updater] check failed: {err}");
        }
    });
}

fn validate_sha256_hex(expected: &str) -> ResultType<String> {
    let normalized = expected.trim().to_ascii_lowercase();
    if normalized.len() != 64 || !normalized.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!("Nieprawidłowa suma kontrolna SHA-256 w manifeście");
    }
    Ok(normalized)
}

fn download_and_verify_artifact(
    download_url: &str,
    expected_sha256: &str,
    expected_size: u64,
) -> ResultType<(PathBuf, u64)> {
    validate_download_url(download_url)?;
    let expected_hex = validate_sha256_hex(expected_sha256)?;

    let parsed = url::Url::parse(download_url)?;
    let filename = parsed
        .path_segments()
        .and_then(|s| s.last())
        .filter(|s| !s.is_empty())
        .unwrap_or("configdesk-update.bin")
        .to_owned();

    let dir = std::env::temp_dir().join("configdesk-updates");
    fs::create_dir_all(&dir)?;
    let file_path = dir.join(&filename);
    let _ = fs::remove_file(&file_path);

    let client = build_http_client(Duration::from_secs(300))?;
    let mut resp = client.get(download_url).send()?.error_for_status()?;
    let total_size = if expected_size > 0 {
        expected_size
    } else {
        resp.content_length().unwrap_or(0)
    };

    let mut file = File::create(&file_path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;

    loop {
        let n = resp.read(&mut buf)?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        hasher.update(&buf[..n]);
        downloaded += n as u64;
        if total_size > 0 {
            let pct = ((downloaded.saturating_mul(100)) / total_size).min(100) as u8;
            let mut guard = UPDATE_STATE.lock().unwrap();
            guard.progress_pct = pct;
        }
    }
    file.flush()?;
    drop(file);

    if expected_size > 0 && downloaded != expected_size {
        let _ = fs::remove_file(&file_path);
        bail!(
            "Rozmiar pobranego pliku ({downloaded}) nie zgadza się z oczekiwanym ({expected_size})"
        );
    }

    let actual_hex = format!("{:x}", hasher.finalize());
    if actual_hex != expected_hex {
        let _ = fs::remove_file(&file_path);
        bail!("Weryfikacja SHA-256 nie powiodła się");
    }

    Ok((file_path, downloaded))
}

#[cfg(target_os = "windows")]
fn install_windows_update(
    file_path: &PathBuf,
    sha256: &str,
    actual_size: u64,
    from_service: bool,
) -> ResultType<()> {
    let path_str = file_path
        .to_str()
        .ok_or_else(|| hbb_common::anyhow::anyhow!("Ścieżka aktualizacji nie jest poprawnym UTF-8"))?;

    if crate::platform::is_installed() {
        if from_service {
            if !crate::updater::has_no_active_conns() {
                bail!("Pominięto auto-aktualizację: trwa aktywna sesja zdalna");
            }
            let session_id = crate::platform::get_current_process_session_id()
                .ok_or_else(|| hbb_common::anyhow::anyhow!("Brak identyfikatora sesji usługi"))?;
            let update_file =
                crate::platform::copy_and_verify_update_file_sha256(path_str, sha256)?;
            let verified_path = update_file.path_str()?.to_owned();
            let handle = crate::platform::launch_privileged_process(
                session_id,
                &format!("\"{verified_path}\" --update"),
            )?;
            if handle.is_null() {
                update_file.cleanup();
                bail!("Nie udało się uruchomić procesu aktualizacji z poziomu usługi");
            }
            unsafe {
                winapi::um::handleapi::CloseHandle(handle);
            }
            update_file.cleanup();
            return Ok(());
        } else {
            return crate::platform::update_to_verified(path_str, sha256, actual_size);
        }
    }

    // Portable mode: spawn the newly downloaded executable detached and exit cleanly.
    std::process::Command::new(file_path).spawn()?;
    std::thread::sleep(Duration::from_millis(300));
    std::process::exit(0);
}

pub fn apply_update_sync(from_service: bool) -> ResultType<()> {
    {
        let guard = UPDATE_STATE.lock().unwrap();
        if guard.updating {
            return Ok(());
        }
    }

    let snapshot = {
        let guard = UPDATE_STATE.lock().unwrap();
        guard.clone()
    };
    let snapshot = if snapshot.latest_version.is_empty() || !snapshot.has_update {
        check_now_sync()?
    } else {
        snapshot
    };

    if !snapshot.has_update || snapshot.download_url.is_empty() {
        return Ok(());
    }

    {
        let mut guard = UPDATE_STATE.lock().unwrap();
        guard.updating = true;
        guard.progress_pct = 0;
        guard.error.clear();
        guard.status_message = "Pobieranie nowej wersji...".to_owned();
    }

    let res: ResultType<()> = (|| {
        let (file_path, actual_size) = download_and_verify_artifact(
            &snapshot.download_url,
            &snapshot.sha256,
            snapshot.size,
        )?;

        {
            let mut guard = UPDATE_STATE.lock().unwrap();
            guard.progress_pct = 100;
            guard.status_message = "Instalowanie aktualizacji...".to_owned();
        }

        #[cfg(target_os = "windows")]
        {
            install_windows_update(&file_path, &snapshot.sha256, actual_size, from_service)?;
        }

        #[cfg(target_os = "linux")]
        {
            let _ = (actual_size, from_service);
            let mut guard = UPDATE_STATE.lock().unwrap();
            guard.status_message = format!(
                "Pobrano pakiet: {} (zainstaluj przez sudo apt install)",
                file_path.display()
            );
        }

        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        {
            let _ = (file_path, actual_size, from_service);
        }

        Ok(())
    })();

    let mut guard = UPDATE_STATE.lock().unwrap();
    guard.updating = false;
    if let Err(ref err) = res {
        guard.error = format!("Błąd aktualizacji: {err}");
        guard.status_message.clear();
    }
    res
}

pub fn spawn_apply_update_manual() {
    std::thread::spawn(|| {
        if let Err(err) = apply_update_sync(false) {
            log::error!("[configdesk-updater] manual update failed: {err}");
        }
    });
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn check_and_auto_update_if_enabled(manually: bool) -> ResultType<()> {
    if !(manually || config::Config::get_bool_option(base::config::keys::OPTION_ALLOW_AUTO_UPDATE))
    {
        return Ok(());
    }
    let status = check_now_sync()?;
    if status.has_update && crate::updater::has_no_active_conns() {
        apply_update_sync(true)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_and_compare_4_part_versions() {
        assert_eq!(parse_version_parts("1.5.5.2"), Some([1, 5, 5, 2]));
        assert_eq!(parse_version_parts("v1.5.5.10"), Some([1, 5, 5, 10]));
        assert_eq!(parse_version_parts("1.5.5"), Some([1, 5, 5, 0]));
        assert_eq!(parse_version_parts("bad.ver"), None);

        assert!(is_newer_version("1.5.5.3", "1.5.5.2"));
        assert!(is_newer_version("v1.7.0.1", "1.5.5.9"));
        assert!(is_newer_version("1.5.5.1", "1.5.5"));
        assert!(!is_newer_version("1.5.5.2", "1.5.5.2"));
        assert!(!is_newer_version("1.5.5.1", "1.5.5.2"));
    }

    #[test]
    fn test_validate_download_url() {
        assert!(validate_download_url(
            "https://github.com/osmeit/configdesk/releases/download/latest/configdesk-1.5.5.3-x86_64.exe"
        )
        .is_ok());
        assert!(validate_download_url(
            "https://objects.githubusercontent.com/github-production-release-asset-2e65be/abc"
        )
        .is_ok());
        assert!(validate_download_url(
            "http://github.com/osmeit/configdesk/releases/download/latest/file.exe"
        )
        .is_err());
        assert!(validate_download_url("https://evil.example.com/file.exe").is_err());
        assert!(validate_download_url("https://github.com:443/osmeit/file.exe").is_err());
        assert!(validate_download_url("https://user@github.com/osmeit/file.exe").is_err());
    }

    #[test]
    fn test_manifest_deserialization() {
        let json = r#"{
            "version": "1.5.5.3",
            "published_at": "2026-12-15T19:00:00Z",
            "release_url": "https://github.com/osmeit/configdesk/releases/tag/latest",
            "windows_x64": {
                "url": "https://github.com/osmeit/configdesk/releases/download/latest/configdesk-1.5.5.3-x86_64.exe",
                "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "size": 28000000
            }
        }"#;
        let parsed: ReleaseManifest = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.version, "1.5.5.3");
        assert_eq!(parsed.windows_x64.as_ref().unwrap().size, 28000000);
        assert!(parsed.linux_x64.is_none());
    }
}
