use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};

pub const BACKUPS: &str = ".backups";
const DEFAULT_GROUP: &str = "General";
const META: &str = ".bbsm.json";
const BACKUPS_KEPT: usize = 10;
const FORBIDDEN: &str = "<>:\"/\\|?*";
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

type Res<T> = Result<T, String>;

#[derive(Serialize)]
pub struct Group {
    pub name: String,
    pub count: usize,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Meta {
    pub note: String,
    pub created: u64,
}

#[derive(Serialize)]
pub struct Save {
    pub name: String,
    pub note: String,
    pub created: u64,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn modified_ms(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn read_meta(dir: &Path) -> Meta {
    fs::read_to_string(dir.join(META))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_else(|| Meta {
            note: String::new(),
            created: modified_ms(&dir.join("userdata0000")),
        })
}

pub fn write_meta(dir: &Path, meta: &Meta) -> Res<()> {
    let text = serde_json::to_string_pretty(meta).map_err(|e| e.to_string())?;
    fs::write(dir.join(META), text).map_err(|e| e.to_string())
}

pub fn check_save_dir(save_dir: &Path) -> Res<()> {
    if !save_dir.join("userdata0000").is_file() {
        return Err("The game save folder has no userdata0000 file. Is it the right folder?".into());
    }
    Ok(())
}

pub fn copy_contents(from: &Path, to: &Path) -> Res<()> {
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(from).map_err(|e| e.to_string())?.flatten() {
        let name = entry.file_name();
        if name == META {
            continue;
        }
        let source = entry.path();
        let target = to.join(&name);
        if source.is_dir() {
            copy_contents(&source, &target)?;
        } else {
            fs::copy(&source, &target).map_err(|e| format!("Copying {}: {e}", name.to_string_lossy()))?;
        }
    }
    Ok(())
}

pub fn snapshot(save_dir: &Path, target: &Path, meta: &Meta) -> Res<()> {
    check_save_dir(save_dir)?;
    let parent = target.parent().ok_or("Invalid save path.")?;
    let staging = parent.join(format!(".staging-{}", now_ms()));
    let result = copy_contents(save_dir, &staging)
        .and_then(|_| write_meta(&staging, meta))
        .and_then(|_| {
            if target.exists() {
                fs::remove_dir_all(target).map_err(|e| e.to_string())?;
            }
            fs::rename(&staging, target).map_err(|e| e.to_string())
        });
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

pub fn validate_name(name: &str) -> Res<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("The name cannot be empty.".into());
    }
    if name.chars().count() > 100 {
        return Err("That name is too long.".into());
    }
    if name.starts_with('.') || name.ends_with('.') {
        return Err("Names cannot start or end with a dot.".into());
    }
    if name.chars().any(|c| FORBIDDEN.contains(c) || c.is_control()) {
        return Err("Names cannot contain < > : \" / \\ | ? *".into());
    }
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    if RESERVED.contains(&stem.as_str()) {
        return Err("That name is reserved by Windows.".into());
    }
    Ok(name.to_string())
}

pub fn group_dir(library: &Path, group: &str) -> Res<PathBuf> {
    if group == BACKUPS {
        return Ok(library.join(BACKUPS));
    }
    Ok(library.join(validate_name(group)?))
}

pub fn subdirs(path: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(path)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .filter(|p| !file_name(p).starts_with('.'))
                .collect()
        })
        .unwrap_or_default();
    dirs.sort_by_key(|p| file_name(p).to_lowercase());
    dirs
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn ensure_absent(target: &Path, source: Option<&Path>) -> Res<()> {
    if !target.exists() {
        return Ok(());
    }
    let same = source
        .map(|s| file_name(s).to_lowercase() == file_name(target).to_lowercase())
        .unwrap_or(false);
    if same {
        Ok(())
    } else {
        Err(format!("\"{}\" already exists.", file_name(target)))
    }
}

pub fn trash(path: &Path) -> Res<()> {
    trash::delete(path).or_else(|_| fs::remove_dir_all(path).map_err(|e| e.to_string()))
}

pub fn list_groups(library: &Path) -> Res<Vec<Group>> {
    fs::create_dir_all(library).map_err(|e| e.to_string())?;
    let mut dirs = subdirs(library);
    if dirs.is_empty() {
        let general = library.join(DEFAULT_GROUP);
        fs::create_dir_all(&general).map_err(|e| e.to_string())?;
        dirs.push(general);
    }
    Ok(dirs
        .iter()
        .map(|dir| Group {
            name: file_name(dir),
            count: subdirs(dir).len(),
        })
        .collect())
}

pub fn create_group(library: &Path, name: &str) -> Res<String> {
    let name = validate_name(name)?;
    let dir = library.join(&name);
    ensure_absent(&dir, None)?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(name)
}

pub fn rename_group(library: &Path, old: &str, new: &str) -> Res<String> {
    let from = group_dir(library, old)?;
    let new = validate_name(new)?;
    let to = library.join(&new);
    ensure_absent(&to, Some(&from))?;
    fs::rename(&from, &to).map_err(|e| e.to_string())?;
    Ok(new)
}

pub fn delete_group(library: &Path, name: &str) -> Res<()> {
    trash(&group_dir(library, name)?)
}

pub fn save_dir_in(library: &Path, group: &str, name: &str) -> Res<PathBuf> {
    let dir = group_dir(library, group)?.join(validate_name(name)?);
    if !dir.is_dir() {
        return Err(format!("\"{name}\" no longer exists."));
    }
    Ok(dir)
}

pub fn list_saves(library: &Path, group: &str) -> Res<Vec<Save>> {
    let mut saves: Vec<Save> = subdirs(&group_dir(library, group)?)
        .iter()
        .map(|dir| {
            let meta = read_meta(dir);
            Save {
                name: file_name(dir),
                note: meta.note,
                created: meta.created,
            }
        })
        .collect();
    if group == BACKUPS {
        saves.sort_by(|a, b| b.created.cmp(&a.created));
    } else {
        saves.sort_by(|a, b| natural_cmp(&a.name, &b.name));
    }
    Ok(saves)
}

pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let take = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut digits = String::new();
                    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
                        digits.push(c);
                        it.next();
                    }
                    digits
                };
                let (da, db) = (take(&mut a), take(&mut b));
                let (ta, tb) = (da.trim_start_matches('0'), db.trim_start_matches('0'));
                let order = ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                let order = x.to_lowercase().cmp(y.to_lowercase());
                if order != Ordering::Equal {
                    return order;
                }
                a.next();
                b.next();
            }
        }
    }
}

pub fn import_save(save_dir: &Path, library: &Path, group: &str, name: &str) -> Res<String> {
    let name = validate_name(name)?;
    let group_path = group_dir(library, group)?;
    let target = group_path.join(&name);
    ensure_absent(&target, None)?;
    fs::create_dir_all(&group_path).map_err(|e| e.to_string())?;
    let meta = Meta {
        note: String::new(),
        created: now_ms(),
    };
    snapshot(save_dir, &target, &meta)?;
    Ok(name)
}

pub fn check_dropped(source: &Path, library: &Path) -> Res<String> {
    if !source.is_dir() {
        return Err(format!("\"{}\" is not a folder. Drop the save folder that holds userdata0000.", file_name(source)));
    }
    if check_save_dir(source).is_err() {
        return Err(format!("\"{}\" has no userdata0000 file, so it is not a Bloodborne save.", file_name(source)));
    }
    let source = fs::canonicalize(source).map_err(|e| e.to_string())?;
    let library = fs::canonicalize(library).map_err(|e| e.to_string())?;
    if library.starts_with(&source) {
        return Err("That folder contains your library, so it cannot be imported.".into());
    }
    Ok(file_name(&source))
}

pub fn import_folder(source: &Path, library: &Path, group: &str, name: &str) -> Res<String> {
    if group == BACKUPS {
        return Err("Saves cannot be added to the auto-backups.".into());
    }
    check_dropped(source, library)?;
    import_save(source, library, group, name)
}

pub fn backup_current(save_dir: &Path, library: &Path, reason: String) -> Res<()> {
    if check_save_dir(save_dir).is_err() {
        return Ok(());
    }
    let dir = library.join(BACKUPS);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut name = chrono::Local::now().format("%Y-%m-%d %H-%M-%S").to_string();
    while dir.join(&name).exists() {
        name.push('+');
    }
    let meta = Meta {
        note: reason,
        created: now_ms(),
    };
    snapshot(save_dir, &dir.join(name), &meta)?;
    let mut backups: Vec<(u64, PathBuf)> = subdirs(&dir)
        .into_iter()
        .map(|p| (read_meta(&p).created, p))
        .collect();
    backups.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, old) in backups.into_iter().skip(BACKUPS_KEPT) {
        let _ = fs::remove_dir_all(old);
    }
    Ok(())
}

fn clear_dir(dir: &Path) -> Res<()> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        let file_type = entry.file_type().map_err(|e| e.to_string())?;
        if file_type.is_dir() {
            fs::remove_dir_all(&path).map_err(|e| e.to_string())?;
        } else {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn load_save(save_dir: &Path, library: &Path, group: &str, name: &str) -> Res<()> {
    let source = save_dir_in(library, group, name)?;
    check_save_dir(&source).map_err(|_| format!("\"{name}\" does not contain a Bloodborne save."))?;
    let target = fs::canonicalize(save_dir).map_err(|_| "The game save folder does not exist.".to_string())?;
    let is_empty = fs::read_dir(&target).map(|mut d| d.next().is_none()).unwrap_or(false);
    if !is_empty && check_save_dir(&target).is_err() {
        return Err("The game save folder does not look like a Bloodborne save, refusing to overwrite it.".into());
    }
    let label = if group == BACKUPS { "auto-backup".to_string() } else { group.to_string() };
    backup_current(&target, library, format!("Before loading {label} / {name}"))?;
    clear_dir(&target)?;
    copy_contents(&source, &target)
}

pub fn replace_save(save_dir: &Path, library: &Path, group: &str, name: &str) -> Res<()> {
    let dir = save_dir_in(library, group, name)?;
    let meta = Meta {
        note: read_meta(&dir).note,
        created: now_ms(),
    };
    snapshot(save_dir, &dir, &meta)
}

pub fn rename_save(library: &Path, group: &str, old: &str, new: &str) -> Res<String> {
    let from = save_dir_in(library, group, old)?;
    let new = validate_name(new)?;
    let to = group_dir(library, group)?.join(&new);
    ensure_absent(&to, Some(&from))?;
    fs::rename(&from, &to).map_err(|e| e.to_string())?;
    Ok(new)
}

pub fn move_save(library: &Path, group: &str, name: &str, to_group: &str) -> Res<()> {
    let from = save_dir_in(library, group, name)?;
    let dest = group_dir(library, to_group)?;
    if !dest.is_dir() {
        return Err(format!("Group \"{to_group}\" does not exist."));
    }
    let to = dest.join(file_name(&from));
    ensure_absent(&to, None)?;
    fs::rename(&from, &to).map_err(|e| e.to_string())
}

pub fn delete_save(library: &Path, group: &str, name: &str) -> Res<()> {
    trash(&save_dir_in(library, group, name)?)
}

pub fn set_note(library: &Path, group: &str, name: &str, note: &str) -> Res<()> {
    let dir = save_dir_in(library, group, name)?;
    let mut meta = read_meta(&dir);
    meta.note = note.trim().to_string();
    write_meta(&dir, &meta)
}

#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
