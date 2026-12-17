use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedStaffPm {
    pub first_message: models::UserCreatedStaffPmMessage,
    pub subject: String,
}
