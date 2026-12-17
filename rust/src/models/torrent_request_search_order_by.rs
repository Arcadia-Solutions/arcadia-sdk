use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TorrentRequestSearchOrderBy {
    #[default]
    #[serde(rename = "upload")]
    Upload,
    #[serde(rename = "bonus_points")]
    BonusPoints,
    #[serde(rename = "voters")]
    Voters,
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "requested_by")]
    RequestedBy,
    #[serde(rename = "filled_at")]
    FilledAt,
    #[serde(rename = "filled_by")]
    FilledBy,
}

impl std::fmt::Display for TorrentRequestSearchOrderBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Upload => "upload",
            Self::BonusPoints => "bonus_points",
            Self::Voters => "voters",
            Self::CreatedAt => "created_at",
            Self::RequestedBy => "requested_by",
            Self::FilledAt => "filled_at",
            Self::FilledBy => "filled_by",
        })
    }
}
