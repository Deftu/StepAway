use std::path::PathBuf;

use super::options::Scope;
use super::{msi, registry};

/// Debug builds must never touch a real install, so they do not look for the packages that older
/// releases were installed from.
pub const REPLACES_OLD_PACKAGES: bool = !cfg!(debug_assertions);

/// A copy that is already on this computer.
#[derive(Clone, Debug, PartialEq)]
pub struct Existing {
    pub location: PathBuf,
    pub scope: Scope,
    pub version: Option<String>,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Made by this module.
    Setup,
    /// Made by the NSIS installer of versions up to 0.6.0.
    OldSetup,
    Msi {
        product_code: String,
    },
}

/// The user's own copy comes first, since that is the one a normal launch would have started.
pub fn find_all() -> Vec<Existing> {
    let mut found = Vec::new();
    found.extend(registry::read(Scope::CurrentUser));
    found.extend(msi::find());
    found.extend(registry::read(Scope::AllUsers));
    found
}
