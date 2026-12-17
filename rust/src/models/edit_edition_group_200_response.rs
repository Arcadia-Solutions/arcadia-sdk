use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditEditionGroup200Response {
    pub data: models::EditionGroup,
    pub side_effects: Vec<models::SideEffect>,
}
