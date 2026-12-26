use super::*;
use tempfile::TempDir;

struct Env {
    _root: TempDir,
    game: PathBuf,
    library: PathBuf,
}

fn env() -> Env {
    let root = TempDir::new().unwrap();
    let game = root.path().join("SPRJ0005");
    fs::create_dir_all(game.join("sce_sys")).unwrap();
    fs::write(game.join("userdata0000"), "first").unwrap();
    fs::write(game.join("sce_sys/param.sfo"), "sfo").unwrap();
    let library = root.path().join("library");
    Env {
        game,
        library,
        _root: root,
    }
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

#[test]
fn rejects_bad_names() {
    for bad in ["", "  ", "a/b", "a\\b", "x:y", ".hidden", "trailing.", "CON", "nul.txt"] {
        assert!(validate_name(bad).is_err(), "{bad} should be rejected");
    }
    assert_eq!(validate_name("  Pre Orphan  ").unwrap(), "Pre Orphan");
}

#[test]
fn creates_default_group() {
    let e = env();
    let groups = list_groups(&e.library).unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].name, "General");
}

#[test]
fn import_copies_save_and_refuses_duplicates() {
    let e = env();
    create_group(&e.library, "No-hit").unwrap();
    import_save(&e.game, &e.library, "No-hit", "Gascoigne").unwrap();
    let stored = e.library.join("No-hit/Gascoigne");
    assert_eq!(read(&stored.join("userdata0000")), "first");
    assert_eq!(read(&stored.join("sce_sys/param.sfo")), "sfo");
    assert!(import_save(&e.game, &e.library, "No-hit", "Gascoigne").is_err());
    assert_eq!(list_saves(&e.library, "No-hit").unwrap().len(), 1);
}

#[test]
fn import_requires_a_real_save() {
    let e = env();
    fs::remove_file(e.game.join("userdata0000")).unwrap();
    create_group(&e.library, "G").unwrap();
    assert!(import_save(&e.game, &e.library, "G", "x").is_err());
}

#[test]
fn load_restores_files_and_backs_up_current() {
    let e = env();
    create_group(&e.library, "G").unwrap();
    import_save(&e.game, &e.library, "G", "start").unwrap();
    fs::write(e.game.join("userdata0000"), "later").unwrap();
    fs::write(e.game.join("userdata0001"), "extra").unwrap();

    load_save(&e.game, &e.library, "G", "start").unwrap();

    assert_eq!(read(&e.game.join("userdata0000")), "first");
    assert!(!e.game.join("userdata0001").exists());
    assert!(!e.game.join(META).exists());
    let backups = list_saves(&e.library, BACKUPS).unwrap();
    assert_eq!(backups.len(), 1);
    let backup = e.library.join(BACKUPS).join(&backups[0].name);
    assert_eq!(read(&backup.join("userdata0000")), "later");
}

#[test]
fn load_keeps_only_recent_backups() {
    let e = env();
    create_group(&e.library, "G").unwrap();
    import_save(&e.game, &e.library, "G", "s").unwrap();
    for _ in 0..BACKUPS_KEPT + 3 {
        load_save(&e.game, &e.library, "G", "s").unwrap();
    }
    assert_eq!(list_saves(&e.library, BACKUPS).unwrap().len(), BACKUPS_KEPT);
}

#[test]
fn load_refuses_folders_that_are_not_saves() {
    let e = env();
    create_group(&e.library, "G").unwrap();
    import_save(&e.game, &e.library, "G", "s").unwrap();
    let other = e.library.parent().unwrap().join("not-a-save");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("important.txt"), "keep me").unwrap();
    assert!(load_save(&other, &e.library, "G", "s").is_err());
    assert_eq!(read(&other.join("important.txt")), "keep me");
}

#[cfg(unix)]
#[test]
fn load_through_symlink_keeps_the_link() {
    let e = env();
    create_group(&e.library, "G").unwrap();
    import_save(&e.game, &e.library, "G", "s").unwrap();
    fs::write(e.game.join("userdata0000"), "changed").unwrap();
    let link = e.library.parent().unwrap().join("bbport-link");
    std::os::unix::fs::symlink(&e.game, &link).unwrap();

    load_save(&link, &e.library, "G", "s").unwrap();

    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(read(&e.game.join("userdata0000")), "first");
}

#[test]
fn replace_keeps_note_and_updates_files() {
    let e = env();
    create_group(&e.library, "G").unwrap();
    import_save(&e.game, &e.library, "G", "s").unwrap();
    set_note(&e.library, "G", "s", "  before boss ").unwrap();
    fs::write(e.game.join("userdata0000"), "newer").unwrap();

    replace_save(&e.game, &e.library, "G", "s").unwrap();

    let saves = list_saves(&e.library, "G").unwrap();
    assert_eq!(saves[0].note, "before boss");
    assert_eq!(read(&e.library.join("G/s/userdata0000")), "newer");
}

#[test]
fn rename_and_move_saves() {
    let e = env();
    create_group(&e.library, "A").unwrap();
    create_group(&e.library, "B").unwrap();
    import_save(&e.game, &e.library, "A", "one").unwrap();
    import_save(&e.game, &e.library, "A", "two").unwrap();

    assert!(rename_save(&e.library, "A", "one", "two").is_err());
    rename_save(&e.library, "A", "one", "One").unwrap();
    move_save(&e.library, "A", "One", "B").unwrap();

    assert_eq!(list_saves(&e.library, "A").unwrap().len(), 1);
    assert_eq!(list_saves(&e.library, "B").unwrap()[0].name, "One");
}

#[test]
fn rename_group_rejects_existing_name() {
    let e = env();
    create_group(&e.library, "A").unwrap();
    create_group(&e.library, "B").unwrap();
    assert!(rename_group(&e.library, "A", "B").is_err());
    assert_eq!(rename_group(&e.library, "A", "Speedrun").unwrap(), "Speedrun");
}

#[test]
fn saves_are_sorted_by_name_with_numbers_in_order() {
    let e = env();
    create_group(&e.library, "G").unwrap();
    for name in ["10 - Orphan", "2 - Gascoigne", "01 - Cleric", "b", "A"] {
        import_save(&e.game, &e.library, "G", name).unwrap();
    }
    let saves = list_saves(&e.library, "G").unwrap();
    let names: Vec<&str> = saves.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["01 - Cleric", "2 - Gascoigne", "10 - Orphan", "A", "b"]);
}

#[test]
fn dropped_folders_are_imported_only_when_they_are_saves() {
    let e = env();
    create_group(&e.library, "G").unwrap();
    assert_eq!(check_dropped(&e.game, &e.library).unwrap(), "SPRJ0005");
    assert_eq!(import_folder(&e.game, &e.library, "G", "Dropped").unwrap(), "Dropped");
    assert_eq!(read(&e.library.join("G/Dropped/userdata0000")), "first");
    assert!(e.game.join("userdata0000").is_file());
    assert!(import_folder(&e.game, &e.library, "G", "Dropped").is_err());
    assert!(import_folder(&e.game, &e.library, BACKUPS, "x").is_err());

    let empty = e.library.parent().unwrap().join("empty");
    fs::create_dir_all(&empty).unwrap();
    assert!(check_dropped(&empty, &e.library).is_err());
    assert!(check_dropped(&e.game.join("userdata0000"), &e.library).is_err());

    let outer = e.library.parent().unwrap();
    fs::write(outer.join("userdata0000"), "x").unwrap();
    assert!(check_dropped(outer, &e.library).is_err());
}
