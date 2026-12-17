use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetUserStaffNotes200Response {
    pub data: Vec<models::UserStaffNoteWithAuthor>,
    pub side_effects: Vec<models::SideEffect>,
}
