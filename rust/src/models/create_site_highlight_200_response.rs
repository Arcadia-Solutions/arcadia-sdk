use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateSiteHighlight200Response {
    pub data: models::SiteHighlight,
    pub side_effects: Vec<models::SideEffect>,
}
