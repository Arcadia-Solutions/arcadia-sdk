use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NotificationStaffPmMessage {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub id: i64,
    pub read_status: bool,
    pub staff_pm_id: i64,
    pub staff_pm_message_id: i64,
    pub staff_pm_subject: String,
}
