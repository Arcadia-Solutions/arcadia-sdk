use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditForumThread200Response {
    pub data: models::ForumThreadEnriched,
    pub side_effects: Vec<models::SideEffect>,
}
