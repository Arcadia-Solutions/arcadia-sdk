use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetAllUserClasses200Response {
    pub data: Vec<models::UserClass>,
    pub side_effects: Vec<models::SideEffect>,
}
