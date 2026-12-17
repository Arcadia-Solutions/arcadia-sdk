use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum DisplayedTopBarStats {
    #[default]
    #[serde(rename = "uploaded")]
    Uploaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "ratio")]
    Ratio,
    #[serde(rename = "torrents")]
    Torrents,
    #[serde(rename = "forum_posts")]
    ForumPosts,
    #[serde(rename = "seeding")]
    Seeding,
    #[serde(rename = "leeching")]
    Leeching,
    #[serde(rename = "seeding_size")]
    SeedingSize,
    #[serde(rename = "average_seeding_time")]
    AverageSeedingTime,
    #[serde(rename = "bonus_points")]
    BonusPoints,
    #[serde(rename = "freeleech_tokens")]
    FreeleechTokens,
    #[serde(rename = "current_streak")]
    CurrentStreak,
}

impl std::fmt::Display for DisplayedTopBarStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Uploaded => "uploaded",
            Self::Downloaded => "downloaded",
            Self::Ratio => "ratio",
            Self::Torrents => "torrents",
            Self::ForumPosts => "forum_posts",
            Self::Seeding => "seeding",
            Self::Leeching => "leeching",
            Self::SeedingSize => "seeding_size",
            Self::AverageSeedingTime => "average_seeding_time",
            Self::BonusPoints => "bonus_points",
            Self::FreeleechTokens => "freeleech_tokens",
            Self::CurrentStreak => "current_streak",
        })
    }
}
