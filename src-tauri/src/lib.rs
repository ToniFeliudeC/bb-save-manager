mod config;
mod data_handling;
mod detect;
mod editing;
mod editor;
mod library;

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

fn library_dir(state: &State<AppState>) -> CmdResult<PathBuf> {
    state
        .config
        .lock()
        .map_err(|e| e.to_string())?
        .library_dir
        .clone()
        .ok_or_else(|| "Choose a library folder first.".to_string())
}

fn save_dir(state: &State<AppState>) -> CmdResult<PathBuf> {
    state
        .config
        .lock()
        .map_err(|e| e.to_string())?
        .save_dir
        .clone()
        .ok_or_else(|| "Choose the game save folder first.".to_string())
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
fn list_groups(state: State<AppState>) -> CmdResult<Vec<library::Group>> {
    library::list_groups(&library_dir(&state)?)
}

#[tauri::command]
fn create_group(state: State<AppState>, name: String) -> CmdResult<String> {
    library::create_group(&library_dir(&state)?, &name)
}

#[tauri::command]
fn rename_group(app: AppHandle, state: State<AppState>, old: String, new: String) -> CmdResult<String> {
    let renamed = library::rename_group(&library_dir(&state)?, &old, &new)?;
    update_config(&app, &state, |c| {
        if let Some(last) = c.last_loaded.as_mut().filter(|last| last.group == old) {
            last.group = renamed.clone();
        }
    })?;
    Ok(renamed)
}

#[tauri::command]
fn delete_group(app: AppHandle, state: State<AppState>, name: String) -> CmdResult<()> {
    library::delete_group(&library_dir(&state)?, &name)?;
    update_config(&app, &state, |c| {
        if c.last_loaded.as_ref().is_some_and(|last| last.group == name) {
            c.last_loaded = None;
        }
    })?;
    Ok(())
}

#[tauri::command]
fn list_saves(state: State<AppState>, group: String) -> CmdResult<Vec<library::Save>> {
    library::list_saves(&library_dir(&state)?, &group)
}

#[tauri::command]
fn import_save(state: State<AppState>, group: String, name: String) -> CmdResult<String> {
    library::import_save(&save_dir(&state)?, &library_dir(&state)?, &group, &name)
}

#[tauri::command]
fn inspect_dropped(state: State<AppState>, path: PathBuf) -> CmdResult<String> {
    library::check_dropped(&path, &library_dir(&state)?)
}

#[tauri::command]
fn import_folder(state: State<AppState>, group: String, path: PathBuf, name: String) -> CmdResult<String> {
    library::import_folder(&path, &library_dir(&state)?, &group, &name)
}

#[tauri::command]
fn load_save(
    app: AppHandle,
    state: State<AppState>,
    group: String,
    name: String,
) -> CmdResult<Config> {
    library::load_save(&save_dir(&state)?, &library_dir(&state)?, &group, &name)?;
    update_config(&app, &state, |c| {
        c.last_loaded = Some(config::SaveRef { group, name })
    })
}

#[tauri::command]
fn replace_save(state: State<AppState>, group: String, name: String) -> CmdResult<()> {
    library::replace_save(&save_dir(&state)?, &library_dir(&state)?, &group, &name)
}

fn retarget_last_loaded(
    app: &AppHandle,
    state: &State<AppState>,
    group: &str,
    name: &str,
    next: Option<config::SaveRef>,
) -> CmdResult<Config> {
    update_config(app, state, |c| {
        let matches = c
            .last_loaded
            .as_ref()
            .is_some_and(|last| last.group == group && last.name == name);
        if matches {
            c.last_loaded = next;
        }
    })
}

#[tauri::command]
fn rename_save(
    app: AppHandle,
    state: State<AppState>,
    group: String,
    old: String,
    new: String,
) -> CmdResult<String> {
    let renamed = library::rename_save(&library_dir(&state)?, &group, &old, &new)?;
    let next = config::SaveRef {
        group: group.clone(),
        name: renamed.clone(),
    };
    retarget_last_loaded(&app, &state, &group, &old, Some(next))?;
    Ok(renamed)
}

#[tauri::command]
fn move_save(
    app: AppHandle,
    state: State<AppState>,
    group: String,
    name: String,
    to: String,
) -> CmdResult<()> {
    library::move_save(&library_dir(&state)?, &group, &name, &to)?;
    let next = config::SaveRef {
        group: to,
        name: name.clone(),
    };
    retarget_last_loaded(&app, &state, &group, &name, Some(next))?;
    Ok(())
}

#[tauri::command]
fn delete_save(app: AppHandle, state: State<AppState>, group: String, name: String) -> CmdResult<()> {
    library::delete_save(&library_dir(&state)?, &group, &name)?;
    retarget_last_loaded(&app, &state, &group, &name, None)?;
    Ok(())
}

#[tauri::command]
fn set_note(state: State<AppState>, group: String, name: String, note: String) -> CmdResult<()> {
    library::set_note(&library_dir(&state)?, &group, &name, &note)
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

#[tauri::command]
fn open_in_library(
    app: AppHandle,
    state: State<AppState>,
    group: String,
    name: Option<String>,
) -> CmdResult<()> {
    let library = library_dir(&state)?;
    let path = match name {
        Some(name) => library::save_dir_in(&library, &group, &name)?,
        None => library::group_dir(&library, &group)?,
    };
    open_folder(app, path)
}

fn resources_dir(app: &AppHandle) -> CmdResult<PathBuf> {
    app.path()
        .resolve("resources/", tauri::path::BaseDirectory::Resource)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_characters(
    app: AppHandle,
    state: State<'_, AppState>,
    group: String,
    name: String,
) -> CmdResult<Vec<editing::Character>> {
    let dir = library::save_dir_in(&library_dir(&state)?, &group, &name)?;
    Ok(editing::characters(&dir, &resources_dir(&app)?))
}

#[tauri::command]
async fn editor_open(
    app: AppHandle,
    state: State<'_, AppState>,
    save: State<'_, editor::MutexSave>,
    target: State<'_, editing::EditTarget>,
    group: String,
    name: String,
    file: String,
) -> CmdResult<serde_json::Value> {
    editing::validate_file(&file)?;
    let library = library_dir(&state)?;
    let dir = library::save_dir_in(&library, &group, &name)?;
    library::backup_current(&dir, &library, format!("Before editing {group} / {name}"))?;
    let data = editing::open(&dir.join(&file), &resources_dir(&app)?, &save, &target)?;
    serde_json::to_value(&data).map_err(|e| e.to_string())
}

#[tauri::command]
async fn editor_save(save: State<'_, editor::MutexSave>, target: State<'_, editing::EditTarget>) -> CmdResult<()> {
    editing::write(&save, &target)
}

#[tauri::command]
async fn editor_is_dirty(save: State<'_, editor::MutexSave>, target: State<'_, editing::EditTarget>) -> CmdResult<bool> {
    editing::is_dirty(&save, &target)
}

#[tauri::command]
fn editor_close(save: State<editor::MutexSave>, target: State<editing::EditTarget>) -> CmdResult<()> {
    editing::close(&save, &target)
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
            app.manage(editing::EditTarget::default());
            app.manage(editor::MutexSave {
                data: Mutex::new(None),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            set_save_dir,
            set_library_dir,
            detect_save_dirs,
            list_groups,
            create_group,
            rename_group,
            delete_group,
            list_saves,
            import_save,
            inspect_dropped,
            import_folder,
            load_save,
            replace_save,
            rename_save,
            move_save,
            delete_save,
            set_note,
            open_folder,
            open_in_library,
            list_characters,
            editor_open,
            editor_save,
            editor_is_dirty,
            editor_close,
            editor::set_flag,
            editor::apply_mask_and,
            editor::apply_mask_or,
            editor::get_isz,
            editor::fix_isz,
            editor::get_playtime,
            editor::set_playtime,
            editor::make_save,
            editor::edit_quantity,
            editor::save,
            editor::return_weapons,
            editor::return_armors,
            editor::return_items,
            editor::return_gem_effects,
            editor::return_rune_effects,
            editor::transform_item,
            editor::edit_stat,
            editor::weapon_stats,
            editor::edit_effect,
            editor::edit_shape,
            editor::edit_slot,
            editor::equip_gem,
            editor::unequip_gem,
            editor::export_appearance,
            editor::import_appearance,
            editor::set_username,
            editor::get_version,
            editor::add_item,
            editor::add_armor_or_weapon,
            editor::edit_coordinates,
            editor::teleport,
            editor::change_weapon_level
        ])
        .run(tauri::generate_context!())
        .expect("failed to run app");
}
