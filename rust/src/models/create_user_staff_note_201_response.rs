use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateUserStaffNote201Response {
    pub data: models::UserStaffNoteWithAuthor,
    pub side_effects: Vec<models::SideEffect>,
}
