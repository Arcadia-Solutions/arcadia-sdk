use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTopTitleGroups200Response {
    pub data: Vec<models::TopTitleGroup>,
    pub side_effects: Vec<models::SideEffect>,
}
