use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BonusPointsEndpoint {
    pub amount: i64,
    pub method: models::HttpMethod,
    pub path_prefix: String,
    pub probability: i32,
}
