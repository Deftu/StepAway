use std::fs::File;
use std::os::windows::fs::OpenOptionsExt;
use tempfile::TempDir;

use super::*;

struct Fixture {
    dir: TempDir,
    source: PathBuf,
    location: PathBuf,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("setup.exe");
    fs::write(&source, "new").unwrap();
    let location = dir.path().join("Apps").join("Step Away");
    Fixture {
        dir,
        source,
        location,
    }
}

impl Fixture {
    fn stage(&self) -> Result<Staged> {
        Staged::copy(&self.source, &self.location, &|_| {})
    }

    fn write(&self, name: &str, content: &str) {
        fs::create_dir_all(&self.location).unwrap();
        fs::write(self.location.join(name), content).unwrap();
    }

    fn files(&self) -> Vec<(String, String)> {
        let mut files: Vec<_> = fs::read_dir(&self.location)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (
                    entry.file_name().into_string().unwrap(),
                    fs::read_to_string(entry.path()).unwrap(),
                )
            })
            .collect();
        files.sort();
        files
    }
}

fn files(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|(name, content)| (name.to_string(), content.to_string()))
        .collect()
}

#[test]
fn installs_into_a_new_folder() {
    let fixture = fixture();
    fixture.stage().unwrap().commit().unwrap().finish();
    assert_eq!(fixture.files(), files(&[(EXE_NAME, "new")]));
}

#[test]
fn updates_leave_no_backup() {
    let fixture = fixture();
    fixture.write(EXE_NAME, "old");
    fixture.write(&format!("{EXE_NAME}.1.old"), "older");
    fixture.stage().unwrap().commit().unwrap().finish();
    assert_eq!(fixture.files(), files(&[(EXE_NAME, "new")]));
}

#[test]
fn rolling_back_restores_the_old_version() {
    let fixture = fixture();
    fixture.write(EXE_NAME, "old");
    fixture.stage().unwrap().commit().unwrap().roll_back();
    assert_eq!(fixture.files(), files(&[(EXE_NAME, "old")]));
}

#[test]
fn rolling_back_a_new_install_removes_its_folders() {
    let fixture = fixture();
    fixture.stage().unwrap().commit().unwrap().roll_back();
    assert!(!fixture.dir.path().join("Apps").exists());

    drop(fixture.stage().unwrap());
    assert!(!fixture.dir.path().join("Apps").exists());
}

#[test]
fn a_locked_executable_survives_a_failed_update() {
    let fixture = fixture();
    fixture.write(EXE_NAME, "old");
    let lock = File::options()
        .read(true)
        .share_mode(0)
        .open(fixture.location.join(EXE_NAME))
        .unwrap();

    assert!(fixture.stage().unwrap().commit().is_err());
    drop(lock);
    assert_eq!(fixture.files(), files(&[(EXE_NAME, "old")]));
}

#[test]
fn removing_keeps_files_that_were_not_installed() {
    let fixture = fixture();
    fixture.write(EXE_NAME, "app");
    fixture.write(OLD_UNINSTALLER_NAME, "uninstaller");
    fixture.write("notes.txt", "mine");
    remove_installed(&fixture.location).unwrap();
    assert_eq!(fixture.files(), files(&[("notes.txt", "mine")]));
}

#[test]
fn removing_takes_the_empty_folder_too() {
    let fixture = fixture();
    fixture.write(EXE_NAME, "app");
    remove_installed(&fixture.location).unwrap();
    assert!(!fixture.location.exists());
    assert!(fixture.dir.path().join("Apps").exists());
}
