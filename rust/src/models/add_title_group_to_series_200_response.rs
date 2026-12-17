use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AddTitleGroupToSeries200Response {
    pub data: models::TitleGroup,
    pub side_effects: Vec<models::SideEffect>,
}
