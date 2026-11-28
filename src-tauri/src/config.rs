use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub save_dir: Option<PathBuf>,
    pub library_dir: Option<PathBuf>,
    pub last_loaded: Option<SaveRef>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SaveRef {
    pub group: String,
    pub name: String,
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join("config.json"))
        .map_err(|e| e.to_string())
}

pub fn load(app: &AppHandle) -> Config {
    let mut config: Config = config_path(app)
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    if config.library_dir.is_none() {
        let resolver = app.path();
        config.library_dir = resolver
            .document_dir()
            .or_else(|_| resolver.home_dir())
            .ok()
            .map(|dir| dir.join("BB Save Manager"));
    }
    config
}

pub fn store(app: &AppHandle, config: &Config) -> Result<(), String> {
    let path = config_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}
