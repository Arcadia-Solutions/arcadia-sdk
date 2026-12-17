use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TitleGroupAppliedTagOrderByColumn {
    #[default]
    #[serde(rename = "tag_name")]
    TagName,
    #[serde(rename = "username")]
    Username,
    #[serde(rename = "title_group_name")]
    TitleGroupName,
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "title_group_tags_amount")]
    TitleGroupTagsAmount,
    #[serde(rename = "content_type")]
    ContentType,
    #[serde(rename = "user_applied_tags_amount")]
    UserAppliedTagsAmount,
}

impl std::fmt::Display for TitleGroupAppliedTagOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TagName => "tag_name",
            Self::Username => "username",
            Self::TitleGroupName => "title_group_name",
            Self::CreatedAt => "created_at",
            Self::TitleGroupTagsAmount => "title_group_tags_amount",
            Self::ContentType => "content_type",
            Self::UserAppliedTagsAmount => "user_applied_tags_amount",
        })
    }
}
