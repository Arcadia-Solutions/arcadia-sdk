use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchSubscriptionsQuery {
    pub order_by_column: models::SubscriptionOrderByColumn,
    pub order_by_direction: models::OrderByDirection,
    pub page: i32,
    pub page_size: i32,
}
