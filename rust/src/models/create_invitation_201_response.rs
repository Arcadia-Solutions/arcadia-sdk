use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateInvitation201Response {
    pub data: models::Invitation,
    pub side_effects: Vec<models::SideEffect>,
}
