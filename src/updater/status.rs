use cargo_packager_updater::Update;
use gpui::SharedString;

pub enum Status {
    UpToDate,
    Checking,
    Available(Box<Update>),
    /// The percentage is missing when the server does not send a content length.
    Downloading(Option<u8>),
    /// Holds what was found so that installing it can be tried again.
    InstallFailed(Box<Update>),
    CheckFailed,
}

impl Status {
    pub fn label(&self) -> SharedString {
        match self {
            Status::UpToDate | Status::Checking | Status::CheckFailed => {
                concat!("v", env!("CARGO_PKG_VERSION")).into()
            }
            Status::Available(update) | Status::InstallFailed(update) => {
                format!("Update to v{}", update.version).into()
            }
            Status::Downloading(Some(percent)) => format!("{percent}%").into(),
            Status::Downloading(None) => "Downloading".into(),
        }
    }

    pub fn description(&self) -> SharedString {
        match self {
            Status::UpToDate => "Check for updates".into(),
            Status::Checking => "Checking for updates...".into(),
            Status::Available(update) => format!("Install v{} and restart", update.version).into(),
            Status::Downloading(_) => "Downloading update...".into(),
            Status::InstallFailed(_) => "The update failed. Click to try again.".into(),
            Status::CheckFailed => "Couldn't check for updates. Click to try again.".into(),
        }
    }

    pub fn has_update(&self) -> bool {
        matches!(self, Status::Available(_) | Status::InstallFailed(_))
    }

    pub fn is_busy(&self) -> bool {
        matches!(self, Status::Checking | Status::Downloading(_))
    }
}
