use cargo_packager_updater::Update;
use gpui::SharedString;

pub enum Status {
    /// A package manager installs updates, so the app does not look for any.
    Managed,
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
    pub fn description(&self) -> SharedString {
        match self {
            Status::Managed => "Your package manager keeps Step Away up to date.".into(),
            Status::UpToDate => concat!(
                "You have the latest version, ",
                env!("CARGO_PKG_VERSION"),
                "."
            )
            .into(),
            Status::Checking => "Checking for a new version...".into(),
            Status::Available(update) => {
                format!("Version {} is ready to install.", update.version).into()
            }
            Status::Downloading(Some(percent)) => format!("Downloading, {percent}% done.").into(),
            Status::Downloading(None) => "Downloading...".into(),
            Status::InstallFailed(update) => {
                format!("Version {} couldn't be installed.", update.version).into()
            }
            Status::CheckFailed => "Couldn't reach the update server.".into(),
        }
    }

    /// What the button next to the description does. There is none when nothing can be done.
    pub fn next_step(&self) -> Option<&'static str> {
        match self {
            Status::Managed => None,
            Status::UpToDate | Status::Checking => Some("Check now"),
            Status::Available(_) | Status::Downloading(_) => Some("Update"),
            Status::InstallFailed(_) | Status::CheckFailed => Some("Try again"),
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(self, Status::Checking | Status::Downloading(_))
    }
}
