use serde::{Deserialize, Serialize};

/// Column a user sorts the threads of a forum sub-category by
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ForumSubCategoryThreadsOrderByColumn {
    #[default]
    #[serde(rename = "name")]
    Name,
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "latest_post")]
    LatestPost,
    #[serde(rename = "posts_amount")]
    PostsAmount,
    #[serde(rename = "views_count")]
    ViewsCount,
}

impl std::fmt::Display for ForumSubCategoryThreadsOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Name => "name",
            Self::CreatedAt => "created_at",
            Self::LatestPost => "latest_post",
            Self::PostsAmount => "posts_amount",
            Self::ViewsCount => "views_count",
        })
    }
}
