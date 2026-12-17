use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchConversations200Response {
    pub data: models::PaginatedResultsConversationSearchResult,
    pub side_effects: Vec<models::SideEffect>,
}
