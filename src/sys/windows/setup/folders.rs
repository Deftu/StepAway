use anyhow::{Context, Result, ensure};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use windows::core::PWSTR;
use windows_sys::Win32::{
    System::Com::CoTaskMemFree,
    UI::Shell::{
        FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_ProgramFiles,
        FOLDERID_Programs, FOLDERID_PublicDesktop, FOLDERID_System, FOLDERID_Windows,
        SHGetKnownFolderPath,
    },
};
use windows_sys::core::GUID;

use super::Scope;

pub fn start_menu(scope: Scope) -> Result<PathBuf> {
    known_folder(match scope {
        Scope::CurrentUser => &FOLDERID_Programs,
        Scope::AllUsers => &FOLDERID_CommonPrograms,
    })
}

pub fn desktop(scope: Scope) -> Result<PathBuf> {
    known_folder(match scope {
        Scope::CurrentUser => &FOLDERID_Desktop,
        Scope::AllUsers => &FOLDERID_PublicDesktop,
    })
}

pub fn local_app_data() -> Result<PathBuf> {
    known_folder(&FOLDERID_LocalAppData)
}

pub fn program_files() -> Result<PathBuf> {
    known_folder(&FOLDERID_ProgramFiles)
}

pub fn windows() -> Result<PathBuf> {
    known_folder(&FOLDERID_Windows)
}

/// Programs that ship with Windows are started from here, since a search could find another file of
/// the same name first.
pub fn system() -> Result<PathBuf> {
    known_folder(&FOLDERID_System)
}

fn known_folder(id: &GUID) -> Result<PathBuf> {
    let mut path = PWSTR::null();
    // SAFETY: `id` and `path` are valid for the call.
    let result = unsafe { SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut path.0) };

    let folder = (!path.is_null()).then(|| {
        // SAFETY: the call stored a null-terminated string there.
        OsString::from_wide(unsafe { path.as_wide() })
    });
    // SAFETY: the caller has to free the string, whether or not the call succeeded.
    unsafe { CoTaskMemFree(path.0.cast()) };

    ensure!(result >= 0, "SHGetKnownFolderPath failed with {result:#x}");
    folder
        .map(PathBuf::from)
        .context("Windows returned no folder")
}
