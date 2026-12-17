use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TorrentRequestVoteCurrency {
    #[default]
    #[serde(rename = "upload")]
    Upload,
    #[serde(rename = "bonus_points")]
    BonusPoints,
}

impl std::fmt::Display for TorrentRequestVoteCurrency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Upload => "upload",
            Self::BonusPoints => "bonus_points",
        })
    }
}
