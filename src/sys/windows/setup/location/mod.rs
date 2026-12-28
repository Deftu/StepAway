#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Component, Path, PathBuf, Prefix};
use windows::core::HSTRING;
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
use windows_sys::Win32::System::WindowsProgramming::{
    DRIVE_CDROM, DRIVE_NO_ROOT_DIR, DRIVE_REMOTE, DRIVE_UNKNOWN,
};

use super::folders;
use crate::identity::APP_ID;

/// Leaves room for the file names below the classic 260 character limit.
const MAX_LENGTH: usize = 200;

/// Checks a folder to install to. The error is a message for the user.
pub fn validate_location(location: &Path) -> Result<(), &'static str> {
    let mut components = location.components();
    let (Some(Component::Prefix(prefix)), Some(Component::RootDir)) =
        (components.next(), components.next())
    else {
        return Err("Choose a full folder path, like C:\\Apps\\Step Away.");
    };
    if !matches!(prefix.kind(), Prefix::Disk(_)) {
        return Err("Choose a folder on this computer.");
    }

    let mut folders = components.peekable();
    if folders.peek().is_none() {
        return Err("Choose a folder, not a whole drive.");
    }
    for folder in folders {
        let valid =
            matches!(folder, Component::Normal(name) if name.to_str().is_some_and(is_valid_name));
        if !valid {
            return Err("That folder name has characters Windows doesn't allow. Try another one.");
        }
    }
    if location.as_os_str().len() > MAX_LENGTH {
        return Err("That folder path is too long. Choose a shorter one.");
    }

    let root = HSTRING::from(format!("{}\\", prefix.as_os_str().to_string_lossy()));
    // SAFETY: `root` is null-terminated and outlives the call.
    match unsafe { GetDriveTypeW(root.as_ptr()) } {
        DRIVE_UNKNOWN | DRIVE_NO_ROOT_DIR => {
            return Err("That drive isn't available. Choose another one.");
        }
        DRIVE_REMOTE | DRIVE_CDROM => return Err("Choose a folder on this computer."),
        _ => {}
    }

    if folders::windows().is_ok_and(|windows| is_inside(location, &windows)) {
        return Err("That folder belongs to Windows. Choose another one.");
    }
    if !nearest_existing(location).is_some_and(Path::is_dir) {
        return Err("There's already a file with that name. Choose another folder.");
    }

    Ok(())
}

fn is_valid_name(name: &str) -> bool {
    const RESERVED: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let is_port = stem.len() == 4
        && stem.is_char_boundary(3)
        && ["COM", "LPT"].contains(&stem[..3].to_ascii_uppercase().as_str())
        && stem.ends_with(|last: char| last.is_ascii_digit());
    let is_reserved = is_port || RESERVED.iter().any(|name| name.eq_ignore_ascii_case(stem));

    !is_reserved
        && !name.ends_with(['.', ' '])
        && !name.contains(|c: char| c.is_control() || "<>:\"/\\|?*".contains(c))
}

/// Whether both paths lead to the same place, even if they are spelled differently.
pub fn same(a: &Path, b: &Path) -> bool {
    comparable(a) == comparable(b)
}

fn is_inside(path: &Path, folder: &Path) -> bool {
    comparable(path).starts_with(comparable(folder))
}

fn comparable(path: &Path) -> PathBuf {
    let path = match nearest_existing(path) {
        Some(existing) => match (fs::canonicalize(existing), path.strip_prefix(existing)) {
            (Ok(resolved), Ok(rest)) => resolved.join(rest),
            _ => path.to_path_buf(),
        },
        None => path.to_path_buf(),
    };
    // Rebuilding from the components drops a trailing separator.
    path.components()
        .map(|component| component.as_os_str().to_string_lossy().to_lowercase())
        .collect()
}

/// Whether this process may create files in `location`, which does not have to exist yet.
pub fn is_writable(location: &Path) -> bool {
    let Some(folder) = nearest_existing(location) else {
        return false;
    };

    // Some folders, like the root of the system drive, allow new folders but no new files.
    let probe = folder.join(format!("{APP_ID}.{}.tmp", std::process::id()));
    let created = if folder == location {
        fs::File::create_new(&probe).map(drop)
    } else {
        fs::create_dir(&probe)
    };
    if created.is_err() {
        return false;
    }

    let removed = if folder == location {
        fs::remove_file(&probe)
    } else {
        fs::remove_dir(&probe)
    };
    if let Err(err) = removed {
        log::warn!("Could not remove {}: {err}", probe.display());
    }
    true
}

fn nearest_existing(path: &Path) -> Option<&Path> {
    path.ancestors().find(|ancestor| ancestor.exists())
}
