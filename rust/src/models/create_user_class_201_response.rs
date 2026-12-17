use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateUserClass201Response {
    pub data: models::UserClass,
    pub side_effects: Vec<models::SideEffect>,
}
