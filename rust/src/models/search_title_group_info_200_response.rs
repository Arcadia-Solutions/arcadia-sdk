use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchTitleGroupInfo200Response {
    pub data: Vec<models::TitleGroupLite>,
    pub side_effects: Vec<models::SideEffect>,
}
