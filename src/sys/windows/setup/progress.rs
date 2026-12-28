use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub step: Step,
    /// How much of the whole job is done, from 0 to 1.
    pub fraction: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    ClosingApp,
    /// Windows is showing its permission prompt.
    AskingPermission,
    CopyingFiles,
    RemovingOldVersion,
    RemovingFiles,
    Finishing,
    Done,
}

impl Step {
    pub fn label(self) -> &'static str {
        match self {
            Self::ClosingApp => "Closing Step Away",
            Self::AskingPermission => "Waiting for your permission",
            Self::CopyingFiles => "Copying files",
            Self::RemovingOldVersion => "Removing the old version",
            Self::RemovingFiles => "Removing files",
            Self::Finishing => "Finishing up",
            Self::Done => "Done",
        }
    }

    pub(super) fn at(self, fraction: f32) -> Progress {
        Progress {
            step: self,
            fraction,
        }
    }
}
