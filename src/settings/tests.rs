use std::fs;
use std::path::PathBuf;
use std::process;

use super::{Inhibitors, Settings, SettingsFile, TIMEOUT_MINUTES};
use crate::action::Action;

/// A folder of its own for each test, removed again at the end.
struct TestDir(PathBuf);

impl TestDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("step-away-{name}-{}", process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self) -> SettingsFile {
        SettingsFile::new(self.0.join("settings.json"))
    }

    fn load(&self, text: &str) -> Settings {
        fs::write(self.0.join("settings.json"), text).unwrap();
        self.file().load()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Files in this exact format already exist on users' machines.
#[test]
fn reads_the_stored_format() {
    let settings = TestDir::new("format").load(
        r#"{
            "is_paused": true,
            "timeout_minutes": 12,
            "inhibitors": { "fullscreen": false, "wakeLocks": true },
            "action": "lock_and_sleep"
        }"#,
    );

    assert_eq!(
        settings,
        Settings {
            timeout_minutes: 12,
            action: Action::LockAndSleep,
            paused: true,
            inhibitors: Inhibitors {
                fullscreen: false,
                wake_locks: true,
            },
        }
    );
}

#[test]
fn a_bad_value_only_resets_its_own_key() {
    let settings = TestDir::new("bad-value")
        .load(r#"{ "timeout_minutes": "soon", "action": "explode", "is_paused": true }"#);

    assert_eq!(
        settings,
        Settings {
            paused: true,
            ..Settings::default()
        }
    );
}

#[test]
fn a_timeout_out_of_range_is_clamped() {
    let dir = TestDir::new("clamp");

    let short = dir.load(r#"{ "timeout_minutes": 0 }"#);
    assert_eq!(short.timeout_minutes, *TIMEOUT_MINUTES.start());

    let long = dir.load(r#"{ "timeout_minutes": 100000 }"#);
    assert_eq!(long.timeout_minutes, *TIMEOUT_MINUTES.end());
}

#[test]
fn a_damaged_file_is_kept_aside() {
    let dir = TestDir::new("damaged");

    assert_eq!(dir.load("{ \"timeout_minu"), Settings::default());
    let kept = fs::read_to_string(dir.0.join("settings.json.damaged")).unwrap();
    assert_eq!(kept, "{ \"timeout_minu");
}

#[test]
fn saved_settings_load_back() {
    let dir = TestDir::new("round-trip");
    let settings = Settings {
        timeout_minutes: 42,
        action: Action::Suspend,
        paused: true,
        inhibitors: Inhibitors {
            fullscreen: true,
            wake_locks: false,
        },
    };

    dir.file().save(&Settings::default()).unwrap();
    dir.file().save(&settings).unwrap();
    assert_eq!(dir.file().load(), settings);
}
