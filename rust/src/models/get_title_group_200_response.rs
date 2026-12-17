use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTitleGroup200Response {
    pub data: models::TitleGroupAndAssociatedData,
    pub side_effects: Vec<models::SideEffect>,
}
