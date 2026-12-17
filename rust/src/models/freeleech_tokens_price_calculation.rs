use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FreeleechTokensPriceCalculation {
    pub base_price: i64,
    pub discount_percent: i32,
    pub final_price: i64,
    pub quantity: i32,
}
