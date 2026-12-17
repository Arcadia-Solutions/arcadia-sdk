use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchBonusPointsLogs200Response {
    pub data: models::PaginatedResultsBonusPointsLog,
    pub side_effects: Vec<models::SideEffect>,
}
