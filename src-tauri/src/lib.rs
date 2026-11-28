mod config;
mod detect;

use config::Config;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

struct AppState {
    config: Mutex<Config>,
}

type CmdResult<T> = Result<T, String>;

fn update_config(
    app: &AppHandle,
    state: &State<AppState>,
    change: impl FnOnce(&mut Config),
) -> CmdResult<Config> {
    let mut config = state.config.lock().map_err(|e| e.to_string())?;
    change(&mut config);
    config::store(app, &config)?;
    Ok(config.clone())
}

#[tauri::command]
fn get_config(state: State<AppState>) -> CmdResult<Config> {
    Ok(state.config.lock().map_err(|e| e.to_string())?.clone())
}

#[tauri::command]
fn set_save_dir(app: AppHandle, state: State<AppState>, path: PathBuf) -> CmdResult<Config> {
    if !path.is_dir() {
        return Err("That folder does not exist.".into());
    }
    update_config(&app, &state, |c| c.save_dir = Some(path))
}

#[tauri::command]
fn set_library_dir(app: AppHandle, state: State<AppState>, path: PathBuf) -> CmdResult<Config> {
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    update_config(&app, &state, |c| c.library_dir = Some(path))
}

#[tauri::command]
fn detect_save_dirs(app: AppHandle) -> Vec<detect::Candidate> {
    detect::find(&app)
}

#[tauri::command]
fn open_folder(app: AppHandle, path: PathBuf) -> CmdResult<()> {
    if !path.is_dir() {
        std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    }
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let mut config = config::load(app.handle());
            if config.save_dir.is_none() {
                if let [only] = detect::find(app.handle()).as_slice() {
                    config.save_dir = Some(only.path.clone());
                    config::store(app.handle(), &config)?;
                }
            }
            app.manage(AppState {
                config: Mutex::new(config),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            set_save_dir,
            set_library_dir,
            detect_save_dirs,
            open_folder
        ])
        .run(tauri::generate_context!())
        .expect("failed to run app");
}
