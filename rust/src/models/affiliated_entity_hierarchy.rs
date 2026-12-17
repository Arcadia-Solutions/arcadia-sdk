use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AffiliatedEntityHierarchy {
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub entity: models::Entity,
    pub entity_id: i64,
    pub id: i64,
    pub roles: Vec<models::EntityRole>,
    pub title_group_id: i32,
}
