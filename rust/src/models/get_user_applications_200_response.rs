use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetUserApplications200Response {
    pub data: models::PaginatedResultsUserApplicationHierarchy,
    pub side_effects: Vec<models::SideEffect>,
}
