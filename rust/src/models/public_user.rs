use crate::models;
use serde::{Deserialize, Serialize};

/// A user's profile as seen by another user. Every statistic that the user can hide with their paranoia settings is optional, and is set to `None` when the requesting user is not allowed to see it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublicUser {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist_comments: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average_seeding_time: Option<i64>,
    pub banned: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus_points: Option<i64>,
    pub class_locked: bool,
    pub class_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collages_started: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub downloaded: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_groups: Option<i32>,
    /// only sent to the user themselves and to staff that can edit them
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forum_posts: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forum_threads: Option<i32>,
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitations: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invited: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<chrono::DateTime<chrono::FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leeching: Option<i32>,
    pub paranoia_hidden_lists: Vec<models::HideableUserList>,
    pub paranoia_hidden_stats: Vec<models::DisplayableUserStats>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub real_downloaded: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub real_uploaded: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_comments: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requests_filled: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requests_voted: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seeding: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seeding_size: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snatched: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_comments: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_group_ratings: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_groups: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrents: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploaded: Option<i64>,
    pub username: String,
    pub warned: bool,
}
