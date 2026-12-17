use serde::{Deserialize, Serialize};

/// User information displayed as a list, that a user can hide with their paranoia settings. Each variant matches the [`DisplayableUserStats`] variant counting the same information: a list is hidden as soon as its count is hidden.
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum HideableUserList {
    #[default]
    #[serde(rename = "torrents")]
    Torrents,
    #[serde(rename = "snatched")]
    Snatched,
    #[serde(rename = "forum_posts")]
    ForumPosts,
    #[serde(rename = "title_group_comments")]
    TitleGroupComments,
    #[serde(rename = "request_comments")]
    RequestComments,
    #[serde(rename = "title_group_ratings")]
    TitleGroupRatings,
}

impl std::fmt::Display for HideableUserList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Torrents => "torrents",
            Self::Snatched => "snatched",
            Self::ForumPosts => "forum_posts",
            Self::TitleGroupComments => "title_group_comments",
            Self::RequestComments => "request_comments",
            Self::TitleGroupRatings => "title_group_ratings",
        })
    }
}
