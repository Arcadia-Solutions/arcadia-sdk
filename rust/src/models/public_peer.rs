use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublicPeer {
    pub agent: String,
    pub downloaded: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    pub left: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<i32>,
    pub seeder: bool,
    pub uploaded: i64,
    pub user: models::UserLite,
}
