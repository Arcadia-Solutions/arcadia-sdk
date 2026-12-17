use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditCssSheet200Response {
    pub data: models::CssSheet,
    pub side_effects: Vec<models::SideEffect>,
}
