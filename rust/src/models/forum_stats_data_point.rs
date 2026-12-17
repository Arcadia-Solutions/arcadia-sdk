use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ForumStatsDataPoint {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute_value: Option<String>,
    pub count: i64,
    pub period: chrono::DateTime<chrono::FixedOffset>,
    pub total_content_length: i64,
}
