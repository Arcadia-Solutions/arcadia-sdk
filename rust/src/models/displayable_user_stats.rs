use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum DisplayableUserStats {
    #[default]
    #[serde(rename = "uploaded")]
    Uploaded,
    #[serde(rename = "real_uploaded")]
    RealUploaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "real_downloaded")]
    RealDownloaded,
    #[serde(rename = "ratio")]
    Ratio,
    #[serde(rename = "title_groups")]
    TitleGroups,
    #[serde(rename = "edition_groups")]
    EditionGroups,
    #[serde(rename = "torrents")]
    Torrents,
    #[serde(rename = "forum_posts")]
    ForumPosts,
    #[serde(rename = "forum_threads")]
    ForumThreads,
    #[serde(rename = "title_group_comments")]
    TitleGroupComments,
    #[serde(rename = "title_group_ratings")]
    TitleGroupRatings,
    #[serde(rename = "request_comments")]
    RequestComments,
    #[serde(rename = "artist_comments")]
    ArtistComments,
    #[serde(rename = "seeding")]
    Seeding,
    #[serde(rename = "leeching")]
    Leeching,
    #[serde(rename = "snatched")]
    Snatched,
    #[serde(rename = "seeding_size")]
    SeedingSize,
    #[serde(rename = "requests_filled")]
    RequestsFilled,
    #[serde(rename = "collages_started")]
    CollagesStarted,
    #[serde(rename = "requests_voted")]
    RequestsVoted,
    #[serde(rename = "average_seeding_time")]
    AverageSeedingTime,
    #[serde(rename = "invited")]
    Invited,
    #[serde(rename = "invitations")]
    Invitations,
    #[serde(rename = "bonus_points")]
    BonusPoints,
    #[serde(rename = "freeleech_tokens")]
    FreeleechTokens,
    #[serde(rename = "current_streak")]
    CurrentStreak,
    #[serde(rename = "highest_streak")]
    HighestStreak,
    #[serde(rename = "joined_at")]
    JoinedAt,
    #[serde(rename = "last_seen")]
    LastSeen,
}

impl std::fmt::Display for DisplayableUserStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Uploaded => "uploaded",
            Self::RealUploaded => "real_uploaded",
            Self::Downloaded => "downloaded",
            Self::RealDownloaded => "real_downloaded",
            Self::Ratio => "ratio",
            Self::TitleGroups => "title_groups",
            Self::EditionGroups => "edition_groups",
            Self::Torrents => "torrents",
            Self::ForumPosts => "forum_posts",
            Self::ForumThreads => "forum_threads",
            Self::TitleGroupComments => "title_group_comments",
            Self::TitleGroupRatings => "title_group_ratings",
            Self::RequestComments => "request_comments",
            Self::ArtistComments => "artist_comments",
            Self::Seeding => "seeding",
            Self::Leeching => "leeching",
            Self::Snatched => "snatched",
            Self::SeedingSize => "seeding_size",
            Self::RequestsFilled => "requests_filled",
            Self::CollagesStarted => "collages_started",
            Self::RequestsVoted => "requests_voted",
            Self::AverageSeedingTime => "average_seeding_time",
            Self::Invited => "invited",
            Self::Invitations => "invitations",
            Self::BonusPoints => "bonus_points",
            Self::FreeleechTokens => "freeleech_tokens",
            Self::CurrentStreak => "current_streak",
            Self::HighestStreak => "highest_streak",
            Self::JoinedAt => "joined_at",
            Self::LastSeen => "last_seen",
        })
    }
}
