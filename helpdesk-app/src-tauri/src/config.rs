use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_SERVER_URL: &str = "https://desk.itcr.pl";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub server_url: String,
    pub token: String,
    pub username: String,
    pub configdesk_exe: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server_url: DEFAULT_SERVER_URL.to_string(),
            token: String::new(),
            username: String::new(),
            configdesk_exe: String::new(),
        }
    }
}

pub fn config_file_path() -> Result<PathBuf, String> {
    let base = dirs::config_dir()
        .ok_or_else(|| "Nie można ustalić katalogu konfiguracji użytkownika.".to_string())?;
    Ok(base.join("ConfigDeskHelpdesk").join("config.json"))
}

pub fn load_config() -> AppConfig {
    let Ok(path) = config_file_path() else {
        return AppConfig::default();
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppConfig::default();
    };
    let mut cfg: AppConfig = serde_json::from_str(&raw).unwrap_or_default();
    if cfg.server_url.trim().is_empty() {
        cfg.server_url = DEFAULT_SERVER_URL.to_string();
    }
    cfg
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_file_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Nie udało się utworzyć katalogu konfiguracji: {e}"))?;
    }
    let body = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Błąd serializacji konfiguracji: {e}"))?;
    fs::write(&path, body).map_err(|e| format!("Błąd zapisu konfiguracji: {e}"))?;
    Ok(())
}
