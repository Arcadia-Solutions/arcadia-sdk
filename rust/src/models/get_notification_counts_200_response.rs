use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetNotificationCounts200Response {
    pub data: models::NotificationCounts,
    pub side_effects: Vec<models::SideEffect>,
}
