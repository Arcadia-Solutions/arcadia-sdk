use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchBonusPointsLogsQuery {
    pub actions: String,
    pub from_date: chrono::DateTime<chrono::FixedOffset>,
    pub order_by_column: models::BonusPointsLogOrderByColumn,
    pub order_by_direction: models::OrderByDirection,
    pub page: i32,
    pub page_size: i32,
    pub to_date: chrono::DateTime<chrono::FixedOffset>,
    /// user whose logs are searched. searching the logs of another user requires the see_foreign_bonus_points_logs permission
    pub user_id: i32,
}
