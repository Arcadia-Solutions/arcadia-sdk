use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UploadPriceCalculation {
    pub base_price: i64,
    pub bytes: i64,
    pub discount_percent: i32,
    pub final_price: i64,
}
