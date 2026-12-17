use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchUserEditChangeLogs200Response {
    pub data: models::PaginatedResultsUserEditChangeLogResult,
    pub side_effects: Vec<models::SideEffect>,
}
