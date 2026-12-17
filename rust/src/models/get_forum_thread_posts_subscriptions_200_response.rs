use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetForumThreadPostsSubscriptions200Response {
    pub data: models::PaginatedResultsForumThreadSubscription,
    pub side_effects: Vec<models::SideEffect>,
}
