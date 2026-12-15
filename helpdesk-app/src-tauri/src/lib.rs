mod api;
mod config;
mod launcher;

use api::{AddressBookForm, DashboardPayload, PeerItem};
use serde::Serialize;
use tauri::State;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_shell::ShellExt;
use tokio::sync::Mutex;

pub fn get_helpdesk_version() -> &'static str {
    option_env!("CONFIGDESK_VERSION")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(include_str!("../../../VERSION").trim())
}

struct AppState {
    config: Mutex<config::AppConfig>,
}

#[derive(Serialize)]
struct AppInfo {
    version: String,
    client_path: String,
    server_url: String,
}

#[derive(Serialize)]
struct SavedSession {
    server_url: String,
    username: String,
    has_token: bool,
    client_path: String,
}

#[tauri::command]
async fn get_app_info(state: State<'_, AppState>) -> Result<AppInfo, String> {
    let cfg = state.config.lock().await.clone();
    let client_path = launcher::detect_configdesk_exe(&cfg.configdesk_exe)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    Ok(AppInfo {
        version: get_helpdesk_version().to_string(),
        client_path,
        server_url: cfg.server_url,
    })
}

#[tauri::command]
async fn get_saved_session(state: State<'_, AppState>) -> Result<SavedSession, String> {
    let cfg = state.config.lock().await.clone();
    let client_path = launcher::detect_configdesk_exe(&cfg.configdesk_exe)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    Ok(SavedSession {
        server_url: cfg.server_url,
        username: cfg.username,
        has_token: !cfg.token.trim().is_empty(),
        client_path,
    })
}

#[tauri::command]
async fn login(
    state: State<'_, AppState>,
    server_url: String,
    username: String,
    password: String,
) -> Result<DashboardPayload, String> {
    let normalized = api::normalize_server_url(&server_url)?;
    let token = api::login(&normalized, &username, &password).await?;
    let dashboard = api::fetch_dashboard(&normalized, &token).await?;

    let mut cfg = state.config.lock().await;
    cfg.server_url = normalized;
    cfg.token = token;
    cfg.username = if dashboard.user.username.is_empty() {
        username.trim().to_string()
    } else {
        dashboard.user.username.clone()
    };
    config::save_config(&cfg)?;

    Ok(dashboard)
}

#[tauri::command]
async fn logout(state: State<'_, AppState>) -> Result<(), String> {
    let (server_url, token) = {
        let mut cfg = state.config.lock().await;
        let old = (cfg.server_url.clone(), cfg.token.clone());
        cfg.token.clear();
        config::save_config(&cfg)?;
        old
    };
    if !token.is_empty() {
        api::logout(&server_url, &token).await;
    }
    Ok(())
}

#[tauri::command]
async fn fetch_dashboard(state: State<'_, AppState>) -> Result<DashboardPayload, String> {
    let cfg = state.config.lock().await.clone();
    if cfg.token.trim().is_empty() {
        return Err("Brak zapisanej sesji. Zaloguj się.".to_string());
    }
    match api::fetch_dashboard(&cfg.server_url, &cfg.token).await {
        Ok(data) => Ok(data),
        Err(err) => {
            if err.contains("wygasła") || err.contains("401") {
                let mut guard = state.config.lock().await;
                guard.token.clear();
                let _ = config::save_config(&guard);
            }
            Err(err)
        }
    }
}

#[tauri::command]
async fn create_ab_entry(
    state: State<'_, AppState>,
    is_admin: bool,
    form: AddressBookForm,
) -> Result<(), String> {
    let cfg = state.config.lock().await.clone();
    api::create_address_book(&cfg.server_url, &cfg.token, is_admin, form).await
}

#[tauri::command]
async fn update_ab_entry(
    state: State<'_, AppState>,
    is_admin: bool,
    form: AddressBookForm,
) -> Result<(), String> {
    let cfg = state.config.lock().await.clone();
    api::update_address_book(&cfg.server_url, &cfg.token, is_admin, form).await
}

#[tauri::command]
async fn delete_ab_entry(
    state: State<'_, AppState>,
    is_admin: bool,
    row_id: i64,
    peer_id: String,
) -> Result<(), String> {
    let cfg = state.config.lock().await.clone();
    api::delete_address_book(&cfg.server_url, &cfg.token, is_admin, row_id, &peer_id).await
}

#[tauri::command]
async fn update_peer_alias(
    state: State<'_, AppState>,
    peer: PeerItem,
    alias: String,
) -> Result<(), String> {
    let cfg = state.config.lock().await.clone();
    api::update_peer_alias(&cfg.server_url, &cfg.token, peer, &alias).await
}

#[tauri::command]
async fn detect_client(state: State<'_, AppState>) -> Result<String, String> {
    let cfg = state.config.lock().await.clone();
    Ok(launcher::detect_configdesk_exe(&cfg.configdesk_exe)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default())
}

#[tauri::command]
async fn pick_client_exe(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let mut builder = app.dialog().file().set_title("Wskaż plik ConfigDesk.exe");
    #[cfg(target_os = "windows")]
    {
        builder = builder.add_filter("ConfigDesk (.exe)", &["exe"]);
    }
    builder.pick_file(move |picked| {
        let path = picked.and_then(|fp| fp.into_path().ok());
        let _ = tx.send(path);
    });

    let picked = rx
        .await
        .map_err(|_| "Anulowano wybór pliku.".to_string())?;
    let Some(path) = picked else {
        return detect_client(state).await;
    };

    let path_str = path.to_string_lossy().to_string();
    let mut cfg = state.config.lock().await;
    cfg.configdesk_exe = path_str.clone();
    config::save_config(&cfg)?;
    Ok(path_str)
}

#[tauri::command]
async fn launch_connection(
    state: State<'_, AppState>,
    peer_id: String,
    mode: String,
) -> Result<String, String> {
    let cfg = state.config.lock().await.clone();
    launcher::launch_configdesk(&cfg.configdesk_exe, &peer_id, &mode)
}

#[tauri::command]
async fn open_external_url(app: tauri::AppHandle, url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("Dozwolone są tylko adresy http:// lub https://.".to_string());
    }
    #[allow(deprecated)]
    app.shell()
        .open(trimmed, None)
        .map_err(|e| format!("Nie udało się otworzyć przeglądarki: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_cfg = config::load_config();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            config: Mutex::new(initial_cfg),
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            get_saved_session,
            login,
            logout,
            fetch_dashboard,
            create_ab_entry,
            update_ab_entry,
            delete_ab_entry,
            update_peer_alias,
            detect_client,
            pick_client_exe,
            launch_connection,
            open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ConfigDesk Helpdesk");
}
