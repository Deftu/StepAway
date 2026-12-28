use anyhow::{Context, Result, anyhow, bail};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::process::Command;
use windows::core::HSTRING;
use windows_sys::Win32::{
    Foundation::{
        ERROR_INSTALL_ALREADY_RUNNING, ERROR_SUCCESS, ERROR_SUCCESS_REBOOT_INITIATED,
        ERROR_SUCCESS_REBOOT_REQUIRED, ERROR_UNKNOWN_PRODUCT,
    },
    System::ApplicationInstallationAndServicing::{
        INSTALLPROPERTY_INSTALLLOCATION, INSTALLPROPERTY_VERSIONSTRING, MSIINSTALLCONTEXT_MACHINE,
        MsiEnumRelatedProductsW, MsiGetProductInfoExW,
    },
};
use windows_sys::core::PCWSTR;

use super::existing::{Existing, Kind, REPLACES_OLD_PACKAGES};
use super::folders;
use super::options::Scope;

/// Shared by every MSI release, see `packaging/windows/main.wxs`.
const UPGRADE_CODE: &str = "{DD2245DD-14D4-5D4B-ACA0-1EBF497A1A43}";
/// A GUID in braces, without the null terminator.
const PRODUCT_CODE_LENGTH: usize = 38;

pub fn find() -> Vec<Existing> {
    if !REPLACES_OLD_PACKAGES {
        return Vec::new();
    }

    (0..)
        .map_while(related_product)
        .filter_map(|product_code| {
            // Anyone can register a product for themselves under any upgrade code. Removing one runs
            // its scripts, so only products an administrator installed may count.
            let version = machine_property(&product_code, INSTALLPROPERTY_VERSIONSTRING)?;
            let location = machine_property(&product_code, INSTALLPROPERTY_INSTALLLOCATION)
                .map(|location| PathBuf::from(location.trim_end_matches('\\')))
                .filter(|location| !location.as_os_str().is_empty())
                .or_else(|| Scope::AllUsers.default_location().ok())?;
            Some(Existing {
                location,
                scope: Scope::AllUsers,
                version: Some(version),
                kind: Kind::Msi { product_code },
            })
        })
        .collect()
}

/// Leaves the settings and the autostart entry alone, since the package never knew about them.
pub fn remove(product_code: &str) -> Result<()> {
    if !REPLACES_OLD_PACKAGES {
        bail!("debug builds do not remove MSI packages");
    }

    let status = Command::new(folders::system()?.join("msiexec.exe"))
        .args(["/x", product_code, "/quiet", "/norestart"])
        .status()
        .context("Couldn't start the Windows installer. Restart your computer and try again.")?;
    match status.code().map(|code| code as u32) {
        Some(
            ERROR_SUCCESS
            | ERROR_SUCCESS_REBOOT_REQUIRED
            | ERROR_SUCCESS_REBOOT_INITIATED
            | ERROR_UNKNOWN_PRODUCT,
        ) => Ok(()),
        Some(ERROR_INSTALL_ALREADY_RUNNING) => {
            bail!("Windows is busy with another install. Let it finish and try again.")
        }
        _ => Err(anyhow!("msiexec failed with {status}").context(
            "Couldn't remove the old version of Step Away. Restart your computer and try again.",
        )),
    }
}

fn related_product(index: u32) -> Option<String> {
    let upgrade_code = HSTRING::from(UPGRADE_CODE);
    let mut product_code = [0; PRODUCT_CODE_LENGTH + 1];
    // SAFETY: `upgrade_code` is null-terminated and the buffer has the documented size.
    let result = unsafe {
        MsiEnumRelatedProductsW(upgrade_code.as_ptr(), 0, index, product_code.as_mut_ptr())
    };
    (result == ERROR_SUCCESS)
        .then(|| String::from_utf16_lossy(&product_code[..PRODUCT_CODE_LENGTH]))
}

/// Returns `None` for products that are not installed for the whole machine.
fn machine_property(product_code: &str, property: PCWSTR) -> Option<String> {
    let product_code = HSTRING::from(product_code);
    let mut value = [0; 1024];
    let mut length = value.len() as u32;
    // SAFETY: the strings are null-terminated and `length` is the size of `value`.
    let result = unsafe {
        MsiGetProductInfoExW(
            product_code.as_ptr(),
            std::ptr::null(),
            MSIINSTALLCONTEXT_MACHINE,
            property,
            value.as_mut_ptr(),
            &mut length,
        )
    };
    (result == ERROR_SUCCESS).then(|| {
        OsString::from_wide(&value[..length as usize])
            .to_string_lossy()
            .into_owned()
    })
}
