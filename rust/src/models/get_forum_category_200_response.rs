use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumCategory200Response {
    pub data: models::ForumCategoryEnriched,
    pub side_effects: Vec<models::SideEffect>,
}
