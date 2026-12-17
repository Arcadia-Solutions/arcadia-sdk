use crate::models;
use serde::{Deserialize, Serialize};

/// Used to create and to edit a calendar, the doors' positions are their index in the list
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedAdventCalendar {
    pub button_text: String,
    pub doors: Vec<models::UserCreatedAdventCalendarDoor>,
    pub late_opening_grace_hours: i32,
    pub late_opening_policy: models::AdventCalendarLateOpeningPolicy,
    pub name: String,
    pub published: bool,
    pub staff_notes: String,
    pub starts_at: chrono::DateTime<chrono::FixedOffset>,
    pub top_message: String,
}
