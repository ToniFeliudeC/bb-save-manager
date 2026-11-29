use super::*;
use tempfile::TempDir;

fn save_dir() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::copy("saves/testsave0", dir.path().join("userdata0000")).unwrap();
    fs::write(dir.path().join("userdata0001"), vec![0u8; 4096]).unwrap();
    dir
}

fn resources() -> PathBuf {
    PathBuf::from("resources")
}

#[test]
fn only_character_files_are_valid() {
    for good in ["userdata0000", "userdata0009"] {
        assert!(validate_file(good).is_ok());
    }
    for bad in ["userdata0010", "backup0000", "../userdata0000", "userdata000a", "userdata00000"] {
        assert!(validate_file(bad).is_err(), "{bad} should be rejected");
    }
}

#[test]
fn finds_only_slots_with_a_character() {
    let dir = save_dir();
    let found = characters(dir.path(), &resources());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].file, "userdata0000");
    assert!(!found[0].name.is_empty());
}

#[test]
fn opening_does_not_touch_the_folder() {
    let dir = save_dir();
    let save = MutexSave { data: Mutex::new(None) };
    let target = EditTarget::default();
    open(&dir.path().join("userdata0000"), &resources(), &save, &target).unwrap();
    let mut names: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["userdata0000", "userdata0001"]);
    assert!(!is_dirty(&save, &target).unwrap());
}

#[test]
fn edits_are_dirty_until_written() {
    let dir = save_dir();
    let path = dir.path().join("userdata0000");
    let save = MutexSave { data: Mutex::new(None) };
    let target = EditTarget::default();
    open(&path, &resources(), &save, &target).unwrap();

    {
        let mut guard = save.data.lock().unwrap();
        let data = guard.as_mut().unwrap();
        let echoes = data.stats.iter().find(|s| s.name == "Echoes").unwrap().clone();
        stats::write_stat(&mut data.file, echoes.rel_offset, echoes.length, echoes.times, echoes.value + 1234);
    }
    assert!(is_dirty(&save, &target).unwrap());

    write(&save, &target).unwrap();
    assert!(!is_dirty(&save, &target).unwrap());

    let reread = SaveData::build(path.to_str().unwrap(), resources()).unwrap();
    let before = SaveData::build("saves/testsave0", resources()).unwrap();
    let value = |s: &SaveData| s.stats.iter().find(|s| s.name == "Echoes").unwrap().value;
    assert_eq!(value(&reread), value(&before) + 1234);
}

#[test]
fn nothing_open_is_an_error() {
    let save = MutexSave { data: Mutex::new(None) };
    let target = EditTarget::default();
    assert!(write(&save, &target).is_err());
    close(&save, &target).unwrap();
}

