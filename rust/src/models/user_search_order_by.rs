use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum UserSearchOrderBy {
    #[default]
    #[serde(rename = "username")]
    Username,
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "uploaded")]
    Uploaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "torrents")]
    Torrents,
    #[serde(rename = "title_groups")]
    TitleGroups,
    #[serde(rename = "title_group_comments")]
    TitleGroupComments,
    #[serde(rename = "forum_posts")]
    ForumPosts,
    #[serde(rename = "forum_threads")]
    ForumThreads,
    #[serde(rename = "bonus_points")]
    BonusPoints,
    #[serde(rename = "seeding")]
    Seeding,
    #[serde(rename = "last_seen")]
    LastSeen,
    #[serde(rename = "title_group_tags_applied")]
    TitleGroupTagsApplied,
    #[serde(rename = "class")]
    Class,
}

impl std::fmt::Display for UserSearchOrderBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Username => "username",
            Self::CreatedAt => "created_at",
            Self::Uploaded => "uploaded",
            Self::Downloaded => "downloaded",
            Self::Torrents => "torrents",
            Self::TitleGroups => "title_groups",
            Self::TitleGroupComments => "title_group_comments",
            Self::ForumPosts => "forum_posts",
            Self::ForumThreads => "forum_threads",
            Self::BonusPoints => "bonus_points",
            Self::Seeding => "seeding",
            Self::LastSeen => "last_seen",
            Self::TitleGroupTagsApplied => "title_group_tags_applied",
            Self::Class => "class",
        })
    }
}
