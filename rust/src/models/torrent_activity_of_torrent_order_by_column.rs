use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TorrentActivityOfTorrentOrderByColumn {
    #[default]
    #[serde(rename = "username")]
    Username,
    #[serde(rename = "seeder")]
    Seeder,
    #[serde(rename = "uploaded")]
    Uploaded,
    #[serde(rename = "real_uploaded")]
    RealUploaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "real_downloaded")]
    RealDownloaded,
    #[serde(rename = "total_seed_time")]
    TotalSeedTime,
    #[serde(rename = "bonus_points")]
    BonusPoints,
    #[serde(rename = "grabbed_at")]
    GrabbedAt,
    #[serde(rename = "completed_at")]
    CompletedAt,
    #[serde(rename = "first_seen_seeding_at")]
    FirstSeenSeedingAt,
    #[serde(rename = "last_seen_seeding_at")]
    LastSeenSeedingAt,
}

impl std::fmt::Display for TorrentActivityOfTorrentOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Username => "username",
            Self::Seeder => "seeder",
            Self::Uploaded => "uploaded",
            Self::RealUploaded => "real_uploaded",
            Self::Downloaded => "downloaded",
            Self::RealDownloaded => "real_downloaded",
            Self::TotalSeedTime => "total_seed_time",
            Self::BonusPoints => "bonus_points",
            Self::GrabbedAt => "grabbed_at",
            Self::CompletedAt => "completed_at",
            Self::FirstSeenSeedingAt => "first_seen_seeding_at",
            Self::LastSeenSeedingAt => "last_seen_seeding_at",
        })
    }
}
