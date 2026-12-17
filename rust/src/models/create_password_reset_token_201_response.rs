use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreatePasswordResetToken201Response {
    pub data: models::GeneratedPasswordResetToken,
    pub side_effects: Vec<models::SideEffect>,
}
