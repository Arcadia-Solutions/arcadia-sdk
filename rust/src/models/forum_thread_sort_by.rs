use serde::{Deserialize, Serialize};

/// The value threads within a forum sub-category are sorted by. Defaults to `LatestPost` and is changeable by users with the edit forum sub-category permission.
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ForumThreadSortBy {
    #[default]
    #[serde(rename = "latest_post")]
    LatestPost,
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "name")]
    Name,
    #[serde(rename = "posts_amount")]
    PostsAmount,
    #[serde(rename = "views_count")]
    ViewsCount,
}

impl std::fmt::Display for ForumThreadSortBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::LatestPost => "latest_post",
            Self::CreatedAt => "created_at",
            Self::Name => "name",
            Self::PostsAmount => "posts_amount",
            Self::ViewsCount => "views_count",
        })
    }
}
