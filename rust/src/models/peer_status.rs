use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum PeerStatus {
    #[default]
    #[serde(rename = "seeding")]
    Seeding,
    #[serde(rename = "leeching")]
    Leeching,
    #[serde(rename = "snatched")]
    Snatched,
    #[serde(rename = "grabbed")]
    Grabbed,
}

impl std::fmt::Display for PeerStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Seeding => "seeding",
            Self::Leeching => "leeching",
            Self::Snatched => "snatched",
            Self::Grabbed => "grabbed",
        })
    }
}
