use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ApiKey {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub last_four: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    pub name: String,
    pub scopes: Vec<models::ApiKeyScope>,
}
