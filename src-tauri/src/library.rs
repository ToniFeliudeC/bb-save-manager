use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

pub const BACKUPS: &str = ".backups";
const DEFAULT_GROUP: &str = "General";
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
