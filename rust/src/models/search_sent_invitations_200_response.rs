use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchSentInvitations200Response {
    pub data: models::PaginatedResultsInvitationHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
