use super::*;

#[test]
fn accepts_folders_that_do_not_exist_yet() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(validate_location(dir.path()), Ok(()));
    assert_eq!(
        validate_location(&dir.path().join("a").join("Step Away")),
        Ok(())
    );
}

#[test]
fn refuses_paths_nothing_can_be_installed_to() {
    for path in [
        "",
        "Step Away",
        r"\Step Away",
        r"C:Step Away",
        r"C:\",
        r"\\server\share\Step Away",
        r"\\?\C:\Step Away",
        r"C:\Apps\..\Step Away",
        r"C:\Apps\Step: Away",
        r"C:\Apps\Step Away.",
        r"C:\Apps\nul",
        r"C:\Apps\com1.d",
    ] {
        assert!(validate_location(Path::new(path)).is_err(), "{path}");
    }
}

#[test]
fn refuses_the_windows_folder() {
    let windows = folders::windows().unwrap();
    assert!(validate_location(&windows).is_err());

    let shouted = windows.to_str().unwrap().to_uppercase();
    assert!(validate_location(&Path::new(&shouted).join("Step Away")).is_err());

    let mut neighbour = windows.into_os_string();
    neighbour.push(" Apps");
    assert_eq!(validate_location(Path::new(&neighbour)), Ok(()));
}

#[test]
fn refuses_a_path_through_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("notes.txt");
    fs::write(&file, "").unwrap();
    assert!(validate_location(&file).is_err());
    assert!(validate_location(&file.join("Step Away")).is_err());
}

#[test]
fn paths_match_regardless_of_spelling() {
    let dir = tempfile::tempdir().unwrap();
    let shouted = format!("{}\\", dir.path().to_str().unwrap().to_uppercase());
    assert!(same(dir.path(), Path::new(&shouted)));
    assert!(!same(dir.path(), &dir.path().join("a")));
}
