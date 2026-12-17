use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdventCalendarLite {
    pub door_count: i64,
    pub id: i32,
    pub name: String,
    pub published: bool,
    pub starts_at: chrono::DateTime<chrono::FixedOffset>,
    pub total_duration_minutes: i64,
}
