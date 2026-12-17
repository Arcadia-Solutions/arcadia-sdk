use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetShopPricing200Response {
    pub data: models::ShopPricing,
    pub side_effects: Vec<models::SideEffect>,
}
