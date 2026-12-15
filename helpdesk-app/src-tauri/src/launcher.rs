use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn sanitize_peer_id(raw: &str) -> Result<String, String> {
    let cleaned: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.is_empty() {
        return Err("Podaj prawidłowy numer ID urządzenia.".to_string());
    }
    if !cleaned
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("ID urządzenia zawiera niedozwolone znaki.".to_string());
    }
    Ok(cleaned)
}

fn find_configdesk_in_dir(dir: &Path) -> Option<PathBuf> {
    let direct = dir.join("ConfigDesk.exe");
    if direct.is_file() {
        return Some(direct);
    }
    let entries = fs::read_dir(dir).ok()?;
    let mut candidates: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| {
                        let lower = n.to_ascii_lowercase();
                        lower.starts_with("configdesk")
                            && lower.ends_with(".exe")
                            && !lower.contains("helpdesk")
                    })
                    .unwrap_or(false)
        })
        .collect();
    candidates.sort();
    candidates.pop()
}

pub fn detect_configdesk_exe(saved_path: &str) -> Option<PathBuf> {
    let saved = saved_path.trim();
    if !saved.is_empty() {
        let p = PathBuf::from(saved);
        if p.is_file() {
            return Some(p);
        }
    }

    #[cfg(target_os = "windows")]
    {
        let mut candidates = vec![
            PathBuf::from(r"C:\Program Files\ConfigDesk\ConfigDesk.exe"),
            PathBuf::from(r"C:\Program Files (x86)\ConfigDesk\ConfigDesk.exe"),
        ];
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local_app_data)
                    .join("ConfigDesk")
                    .join("ConfigDesk.exe"),
            );
        }
        for c in candidates {
            if c.is_file() {
                return Some(c);
            }
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                if let Some(found) = find_configdesk_in_dir(dir) {
                    return Some(found);
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let candidates = [
            PathBuf::from("/usr/bin/configdesk"),
            PathBuf::from("/usr/share/configdesk/configdesk"),
        ];
        for c in candidates {
            if c.is_file() {
                return Some(c);
            }
        }
    }

    None
}

pub fn launch_configdesk(saved_path: &str, peer_id: &str, mode: &str) -> Result<String, String> {
    let clean_id = sanitize_peer_id(peer_id)?;
    let flag = match mode {
        "connect" => "--connect",
        "file" => "--file-transfer",
        "terminal" => "--terminal",
        _ => "--connect",
    };

    let exe = detect_configdesk_exe(saved_path).ok_or_else(|| {
        "Nie znaleziono ConfigDesk.exe. Zainstaluj ConfigDesk lub wskaż plik na dole okna."
            .to_string()
    })?;

    Command::new(&exe)
        .args([flag, &clean_id])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Nie udało się uruchomić {}: {e}", exe.display()))?;

    Ok(exe.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_peer_id() {
        assert_eq!(sanitize_peer_id("155 657 2649").unwrap(), "1556572649");
        assert_eq!(sanitize_peer_id("  peer-01_a ").unwrap(), "peer-01_a");
        assert!(sanitize_peer_id("").is_err());
        assert!(sanitize_peer_id("12345; calc").is_err());
        assert!(sanitize_peer_id("123&whoami").is_err());
    }
}
