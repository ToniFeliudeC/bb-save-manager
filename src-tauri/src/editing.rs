use crate::data_handling::{file::FileData, save::SaveData, stats, username::Username};
use crate::editor::MutexSave;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const SLOTS: usize = 10;

type Res<T> = Result<T, String>;

#[derive(Default)]
pub struct EditTarget {
    pub path: Mutex<Option<PathBuf>>,
}

#[derive(Serialize)]
pub struct Character {
    pub file: String,
    pub name: String,
    pub level: u32,
}

pub fn validate_file(file: &str) -> Res<()> {
    let valid = file.len() == 12
        && file.starts_with("userdata")
        && file[8..].chars().all(|c| c.is_ascii_digit())
        && file[8..].parse::<usize>().is_ok_and(|n| n < SLOTS);
    if valid {
        Ok(())
    } else {
        Err(format!("\"{file}\" is not a character file."))
    }
}

pub fn characters(dir: &Path, resources: &Path) -> Vec<Character> {
    (0..SLOTS)
        .filter_map(|slot| {
            let file = format!("userdata{slot:04}");
            let path = dir.join(&file);
            let data = FileData::build(path.to_str()?, resources.to_path_buf()).ok()?;
            let name = Username::build(&data).string.trim_matches('\0').trim().to_string();
            let level = stats::new(&data)
                .ok()?
                .iter()
                .find(|s| s.name == "Level")
                .map(|s| s.value)
                .unwrap_or(0);
            Some(Character { file, name, level })
        })
        .collect()
}

pub fn open(path: &Path, resources: &Path, save: &MutexSave, target: &EditTarget) -> Res<SaveData> {
    let text = path.to_str().ok_or("Invalid path.")?;
    let data = SaveData::build(text, resources.to_path_buf())
        .map_err(|_| "This character could not be read.".to_string())?;
    *save.data.lock().map_err(|e| e.to_string())? = Some(data.clone());
    *target.path.lock().map_err(|e| e.to_string())? = Some(path.to_path_buf());
    Ok(data)
}

fn current(save: &MutexSave, target: &EditTarget) -> Res<(Vec<u8>, PathBuf)> {
    let bytes = save
        .data
        .lock()
        .map_err(|e| e.to_string())?
        .as_ref()
        .map(|s| s.file.bytes.clone())
        .ok_or("Nothing is open in the editor.")?;
    let path = target
        .path
        .lock()
        .map_err(|e| e.to_string())?
        .clone()
        .ok_or("Nothing is open in the editor.")?;
    Ok((bytes, path))
}

pub fn write(save: &MutexSave, target: &EditTarget) -> Res<()> {
    let (bytes, path) = current(save, target)?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}

pub fn is_dirty(save: &MutexSave, target: &EditTarget) -> Res<bool> {
    let (bytes, path) = current(save, target)?;
    Ok(fs::read(path).map(|disk| disk != bytes).unwrap_or(true))
}

pub fn close(save: &MutexSave, target: &EditTarget) -> Res<()> {
    *save.data.lock().map_err(|e| e.to_string())? = None;
    *target.path.lock().map_err(|e| e.to_string())? = None;
    Ok(())
}


#[cfg(test)]
#[path = "editing_tests.rs"]
mod tests;
