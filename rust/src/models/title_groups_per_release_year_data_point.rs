use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupsPerReleaseYearDataPoint {
    pub count: i64,
    /// null when the title group has no release date
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
}
