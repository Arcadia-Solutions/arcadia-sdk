use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchUnauthorizedAccessLogs200Response {
    pub data: models::PaginatedResultsUnauthorizedAccess,
    pub side_effects: Vec<models::SideEffect>,
}
