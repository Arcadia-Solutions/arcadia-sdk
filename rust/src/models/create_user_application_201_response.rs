use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateUserApplication201Response {
    pub data: models::UserApplication,
    pub side_effects: Vec<models::SideEffect>,
}
