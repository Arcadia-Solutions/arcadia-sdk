use crate::models;
use serde::{Deserialize, Serialize};

/// A user as seen in the user search. Like in [`PublicUser`], every statistic that the user can hide with their paranoia settings is set to `None` when the requesting user may not see it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginatedResultsUserSearchResultResultsInner {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    pub banned: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus_points: Option<i64>,
    pub class_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub downloaded: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forum_posts: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forum_threads: Option<i32>,
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub paranoia_hidden_stats: Vec<models::DisplayableUserStats>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seeding: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_comments: Option<i32>,
    pub title_group_tags_applied: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_groups: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrents: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploaded: Option<i64>,
    pub username: String,
    pub warned: bool,
}
