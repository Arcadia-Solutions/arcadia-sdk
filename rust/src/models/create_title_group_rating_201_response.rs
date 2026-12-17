use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateTitleGroupRating201Response {
    pub data: models::TitleGroupRating,
    pub side_effects: Vec<models::SideEffect>,
}
