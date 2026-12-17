use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublishedAdventCalendar {
    pub doors: Vec<models::AdventCalendarDoorForUser>,
    pub ends_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i32,
    pub name: String,
    pub starts_at: chrono::DateTime<chrono::FixedOffset>,
    pub top_message: String,
}
