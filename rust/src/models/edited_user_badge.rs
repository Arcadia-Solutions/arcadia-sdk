use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedUserBadge {
    pub badge_type: models::UserBadgeType,
    pub category_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub criteria: Option<models::UserBadgeCriteria>,
    pub description: String,
    pub id: i32,
    pub image_url: String,
    pub is_secret: bool,
    pub name: String,
    pub revoke_when_criteria_unmet: bool,
}
