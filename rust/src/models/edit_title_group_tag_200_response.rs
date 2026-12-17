use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditTitleGroupTag200Response {
    pub data: models::TitleGroupTag,
    pub side_effects: Vec<models::SideEffect>,
}
