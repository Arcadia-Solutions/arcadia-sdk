use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserBadgeCriteriaOneOf3 {
    pub calendar_id: i32,
    /// only the doors with these names are counted, every door is counted when empty
    #[serde(skip_serializing_if = "Option::is_none")]
    pub door_names: Option<Vec<String>>,
    pub minimum_opened_door_amount: i32,
    pub r#type: Type,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Type {
    #[default]
    #[serde(rename = "advent_calendar_doors")]
    AdventCalendarDoors,
}
