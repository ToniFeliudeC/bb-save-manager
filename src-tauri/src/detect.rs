use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub path: PathBuf,
    pub sources: Vec<String>,
    pub modified: u64,
}

fn roots(app: &AppHandle) -> Vec<(&'static str, PathBuf)> {
    let mut roots = Vec::new();
    let resolver = app.path();
    let mut bases: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = resolver.data_dir() {
        bases.push(dir);
    }
    if let Ok(dir) = resolver.local_data_dir() {
        bases.push(dir);
    }
    if let Ok(home) = resolver.home_dir() {
        bases.push(home.join(".var/app/net.shadps4.shadPS4/data"));
        bases.push(home.join(".var/app/net.shadps4.shadPS4/.local/share"));
    }
    for base in bases {
        roots.push(("shadPS4", base.join("shadPS4").join("savedata")));
        roots.push(("shadPS4", base.join("shadPS4").join("user").join("savedata")));
        roots.push(("bbport", base.join("bbport").join("user").join("savedata")));
    }
    roots
}

fn subdirs(path: &Path) -> Vec<PathBuf> {
    fs::read_dir(path)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default()
}

fn is_bloodborne_save(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    name.starts_with("SPRJ") && !name.contains('.') && path.join("userdata0000").is_file()
}

fn modified(path: &Path) -> u64 {
    fs::metadata(path.join("userdata0000"))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn find(app: &AppHandle) -> Vec<Candidate> {
    let mut found: Vec<(PathBuf, Candidate)> = Vec::new();
    for (source, root) in roots(app) {
        for user in subdirs(&root) {
            for title in subdirs(&user) {
                for save in subdirs(&title).into_iter().filter(|p| is_bloodborne_save(p)) {
                    let real = fs::canonicalize(&save).unwrap_or_else(|_| save.clone());
                    match found.iter_mut().find(|(r, _)| *r == real) {
                        Some((_, existing)) => {
                            if !existing.sources.iter().any(|s| s == source) {
                                existing.sources.push(source.to_string());
                            }
                        }
                        None => found.push((
                            real.clone(),
                            Candidate {
                                modified: modified(&save),
                                path: save,
                                sources: vec![source.to_string()],
                            },
                        )),
                    }
                }
            }
        }
    }
    let mut candidates: Vec<Candidate> = found.into_iter().map(|(_, c)| c).collect();
    candidates.sort_by(|a, b| b.modified.cmp(&a.modified));
    candidates
}
