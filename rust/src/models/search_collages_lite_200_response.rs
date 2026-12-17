use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchCollagesLite200Response {
    pub data: Vec<models::CollageLite>,
    pub side_effects: Vec<models::SideEffect>,
}
