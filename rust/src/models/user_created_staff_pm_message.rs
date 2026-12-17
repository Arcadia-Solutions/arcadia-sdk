use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedStaffPmMessage {
    pub content: String,
    pub staff_pm_id: i64,
}
