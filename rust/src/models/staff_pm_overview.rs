use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StaffPmOverview {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by: models::UserLiteAvatar,
    pub id: i64,
    pub last_message: models::StaffPmMessageHierarchyLite,
    pub resolved: bool,
    pub subject: String,
}
