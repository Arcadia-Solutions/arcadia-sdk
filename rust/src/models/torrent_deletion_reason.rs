use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TorrentDeletionReason {
    #[default]
    #[serde(rename = "trumped")]
    Trumped,
    #[serde(rename = "duplicate")]
    Duplicate,
    #[serde(rename = "other")]
    Other,
}

impl std::fmt::Display for TorrentDeletionReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Trumped => "trumped",
            Self::Duplicate => "duplicate",
            Self::Other => "other",
        })
    }
}
