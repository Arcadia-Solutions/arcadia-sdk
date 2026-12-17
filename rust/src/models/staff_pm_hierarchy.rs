use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StaffPmHierarchy {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLiteAvatar,
    pub id: i64,
    pub messages: Vec<models::StaffPmMessageHierarchy>,
    pub resolved: bool,
    pub subject: String,
}
