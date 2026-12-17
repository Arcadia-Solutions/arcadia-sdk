use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateTitleGroupComment200Response {
    pub data: models::TitleGroupComment,
    pub side_effects: Vec<models::SideEffect>,
}
