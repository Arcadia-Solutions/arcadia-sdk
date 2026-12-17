use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTitleGroupBookmark200Response {
    pub data: models::TitleGroupBookmark,
    pub side_effects: Vec<models::SideEffect>,
}
