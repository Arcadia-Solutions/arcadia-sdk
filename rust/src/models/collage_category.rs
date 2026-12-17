use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum CollageCategory {
    #[default]
    #[serde(rename = "Personal")]
    Personal,
    #[serde(rename = "Staff Picks")]
    StaffPicks,
    #[serde(rename = "External")]
    External,
    #[serde(rename = "Theme")]
    Theme,
}

impl std::fmt::Display for CollageCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Personal => "Personal",
            Self::StaffPicks => "Staff Picks",
            Self::External => "External",
            Self::Theme => "Theme",
        })
    }
}
