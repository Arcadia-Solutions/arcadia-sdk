use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum SnatchedTorrentBonusPointsTransferredTo {
    #[default]
    #[serde(rename = "uploader")]
    Uploader,
    #[serde(rename = "current_seeders")]
    CurrentSeeders,
}

impl std::fmt::Display for SnatchedTorrentBonusPointsTransferredTo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Uploader => "uploader",
            Self::CurrentSeeders => "current_seeders",
        })
    }
}
