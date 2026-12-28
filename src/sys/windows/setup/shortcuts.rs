use anyhow::{Context, Result};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use windows::Win32::{
    Storage::EnhancedStorage::PKEY_AppUserModel_ID,
    System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize, IPersistFile,
    },
    UI::Shell::{IShellLinkW, PropertiesSystem::IPropertyStore, ShellLink},
};
use windows::core::{HSTRING, Interface};

use super::files::EXE_NAME;
use super::folders;
use super::options::Scope;
use crate::identity::{APP_ID, APP_NAME};

/// Creates the shortcuts, or removes the one on the desktop if it is not wanted.
pub fn update(scope: Scope, location: &Path, desktop: bool) -> Result<()> {
    create(&in_start_menu(scope)?, location)?;

    let desktop_shortcut = in_desktop(scope)?;
    if desktop {
        create(&desktop_shortcut, location)
    } else {
        remove_file(&desktop_shortcut)
    }
}

pub fn remove(scope: Scope) -> Result<()> {
    remove_file(&in_start_menu(scope)?)?;
    remove_file(&in_desktop(scope)?)
}

pub fn on_desktop() -> bool {
    [Scope::CurrentUser, Scope::AllUsers]
        .into_iter()
        .any(|scope| in_desktop(scope).is_ok_and(|shortcut| shortcut.exists()))
}

fn in_start_menu(scope: Scope) -> Result<PathBuf> {
    Ok(folders::start_menu(scope)?.join(format!("{APP_NAME}.lnk")))
}

fn in_desktop(scope: Scope) -> Result<PathBuf> {
    Ok(folders::desktop(scope)?.join(format!("{APP_NAME}.lnk")))
}

fn create(shortcut: &Path, location: &Path) -> Result<()> {
    let _com = Com::init();
    let exe = HSTRING::from(location.join(EXE_NAME).as_path());

    // SAFETY: COM is initialized on this thread for as long as the objects live, and every string
    // outlives the call it is passed to.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(&exe)?;
        link.SetWorkingDirectory(&HSTRING::from(location))?;
        link.SetDescription(&HSTRING::from(env!("CARGO_PKG_DESCRIPTION")))?;
        link.SetIconLocation(&exe, 0)?;

        // Windows only shows notifications from apps whose shortcut carries the same ID.
        let properties: IPropertyStore = link.cast()?;
        properties.SetValue(&PKEY_AppUserModel_ID, &APP_ID.into())?;
        properties.Commit()?;

        link.cast::<IPersistFile>()?
            .Save(&HSTRING::from(shortcut), true)
    }
    .with_context(|| format!("failed to create {}", shortcut.display()))
}

fn remove_file(shortcut: &Path) -> Result<()> {
    match fs::remove_file(shortcut) {
        Err(err) if err.kind() != ErrorKind::NotFound => {
            Err(err).with_context(|| format!("failed to remove {}", shortcut.display()))
        }
        _ => Ok(()),
    }
}

/// Initializes COM on this thread until dropped.
pub struct Com {
    initialized: bool,
}

impl Com {
    pub fn init() -> Self {
        // SAFETY: a successful call is paired with `CoUninitialize` below.
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        // It only fails when the thread already uses COM in another mode, which works as well.
        Self {
            initialized: result.is_ok(),
        }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: pairs with the successful call in `init`, on the same thread because the
            // value never leaves the function that created it.
            unsafe { CoUninitialize() };
        }
    }
}
