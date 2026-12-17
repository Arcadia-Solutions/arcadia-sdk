use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum UserBadgeType {
    #[default]
    #[serde(rename = "manual")]
    Manual,
    #[serde(rename = "torrents_uploaded")]
    TorrentsUploaded,
    #[serde(rename = "forum_posts")]
    ForumPosts,
    #[serde(rename = "forum_threads")]
    ForumThreads,
    #[serde(rename = "advent_calendar_doors")]
    AdventCalendarDoors,
    #[serde(rename = "account_age")]
    AccountAge,
    #[serde(rename = "title_group_ratings")]
    TitleGroupRatings,
}

impl std::fmt::Display for UserBadgeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Manual => "manual",
            Self::TorrentsUploaded => "torrents_uploaded",
            Self::ForumPosts => "forum_posts",
            Self::ForumThreads => "forum_threads",
            Self::AdventCalendarDoors => "advent_calendar_doors",
            Self::AccountAge => "account_age",
            Self::TitleGroupRatings => "title_group_ratings",
        })
    }
}
