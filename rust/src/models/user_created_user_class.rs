use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedUserClass {
    pub automatic_demotion: bool,
    pub automatic_promotion: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_snatches_per_day: Option<i32>,
    pub name: String,
    pub new_permissions: Vec<models::UserPermission>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_user_class: Option<String>,
    pub promotion_allowed_while_warned: bool,
    pub promotion_cost_bonus_points: i64,
    pub required_account_age_in_days: i32,
    pub required_average_seeding_time_in_hours: i32,
    pub required_downloaded: i64,
    pub required_forum_posts: i32,
    pub required_forum_posts_in_unique_threads: i32,
    pub required_ratio: f64,
    pub required_seeding_size: i64,
    pub required_title_group_comments: i32,
    pub required_torrent_snatched: i32,
    pub required_torrent_uploads: i32,
    pub required_torrent_uploads_in_unique_title_groups: i32,
    pub required_uploaded: i64,
}
