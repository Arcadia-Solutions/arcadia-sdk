use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserBadgeCriteriaOneOf {
    pub minimum_title_group_amount: i64,
    pub search: models::TorrentSearch,
    pub r#type: Type,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Type {
    #[default]
    #[serde(rename = "torrents_uploaded")]
    TorrentsUploaded,
}
