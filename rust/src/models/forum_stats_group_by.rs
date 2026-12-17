use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ForumStatsGroupBy {
    #[default]
    #[serde(rename = "none")]
    None,
    #[serde(rename = "category")]
    Category,
    #[serde(rename = "sub_category")]
    SubCategory,
    #[serde(rename = "thread")]
    Thread,
    #[serde(rename = "user")]
    User,
    #[serde(rename = "user_class")]
    UserClass,
}

impl std::fmt::Display for ForumStatsGroupBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::None => "none",
            Self::Category => "category",
            Self::SubCategory => "sub_category",
            Self::Thread => "thread",
            Self::User => "user",
            Self::UserClass => "user_class",
        })
    }
}
