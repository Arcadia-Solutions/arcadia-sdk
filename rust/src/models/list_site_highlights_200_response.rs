use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ListSiteHighlights200Response {
    pub data: Vec<models::SiteHighlight>,
    pub side_effects: Vec<models::SideEffect>,
}
