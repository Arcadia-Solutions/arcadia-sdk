use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserEarnedBadgeWithDetails {
    pub awarded_at: chrono::DateTime<chrono::FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub awarded_by_id: Option<i32>,
    pub badge_category_id: i32,
    pub badge_description: String,
    pub badge_id: i32,
    pub badge_image_url: String,
    pub badge_is_secret: bool,
    pub badge_name: String,
    pub badge_type: models::UserBadgeType,
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub user_id: i32,
}
