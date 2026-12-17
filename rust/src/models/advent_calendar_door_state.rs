use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum AdventCalendarDoorState {
    #[default]
    #[serde(rename = "locked")]
    Locked,
    #[serde(rename = "openable")]
    Openable,
    #[serde(rename = "opened")]
    Opened,
    #[serde(rename = "missed")]
    Missed,
}

impl std::fmt::Display for AdventCalendarDoorState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Locked => "locked",
            Self::Openable => "openable",
            Self::Opened => "opened",
            Self::Missed => "missed",
        })
    }
}
