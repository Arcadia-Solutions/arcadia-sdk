use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdventCalendarDoorForUser {
    pub ends_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked_message: Option<String>,
    pub name: String,
    pub openable_until: chrono::DateTime<chrono::FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening: Option<models::AdventCalendarDoorOpeningResult>,
    pub position: i32,
    pub requires_passphrase: bool,
    pub starts_at: chrono::DateTime<chrono::FixedOffset>,
    pub state: models::AdventCalendarDoorState,
}
