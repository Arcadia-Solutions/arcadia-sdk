use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateUserApplication {
    pub status: models::UserApplicationStatus,
    pub user_application_id: i64,
}
