use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditWikiArticle200Response {
    pub data: models::WikiArticle,
    pub side_effects: Vec<models::SideEffect>,
}
