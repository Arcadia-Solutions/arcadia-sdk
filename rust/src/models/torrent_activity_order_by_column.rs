use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TorrentActivityOrderByColumn {
    #[default]
    #[serde(rename = "grabbed_at")]
    GrabbedAt,
    #[serde(rename = "total_seed_time")]
    TotalSeedTime,
    #[serde(rename = "uploaded")]
    Uploaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "torrent_size")]
    TorrentSize,
    #[serde(rename = "torrent_seeders")]
    TorrentSeeders,
    #[serde(rename = "bonus_points")]
    BonusPoints,
    #[serde(rename = "bonus_points_per_day")]
    BonusPointsPerDay,
    #[serde(rename = "first_seen_seeding_at")]
    FirstSeenSeedingAt,
    #[serde(rename = "last_seen_seeding_at")]
    LastSeenSeedingAt,
}

impl std::fmt::Display for TorrentActivityOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::GrabbedAt => "grabbed_at",
            Self::TotalSeedTime => "total_seed_time",
            Self::Uploaded => "uploaded",
            Self::Downloaded => "downloaded",
            Self::TorrentSize => "torrent_size",
            Self::TorrentSeeders => "torrent_seeders",
            Self::BonusPoints => "bonus_points",
            Self::BonusPointsPerDay => "bonus_points_per_day",
            Self::FirstSeenSeedingAt => "first_seen_seeding_at",
            Self::LastSeenSeedingAt => "last_seen_seeding_at",
        })
    }
}
