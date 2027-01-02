use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MasterGroup {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    /// the links shared by all the title groups of the master group
    pub external_links: Vec<String>,
    pub id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub updated_at: chrono::DateTime<chrono::FixedOffset>,
}
