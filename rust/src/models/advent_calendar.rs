use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdventCalendar {
    pub button_text: String,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub doors: Vec<models::AdventCalendarDoor>,
    pub id: i32,
    pub late_opening_grace_hours: i32,
    pub late_opening_policy: models::AdventCalendarLateOpeningPolicy,
    pub name: String,
    pub published: bool,
    pub staff_notes: String,
    pub starts_at: chrono::DateTime<chrono::FixedOffset>,
    pub top_message: String,
}
