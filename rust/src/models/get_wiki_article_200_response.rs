use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetWikiArticle200Response {
    pub data: models::WikiArticleHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
