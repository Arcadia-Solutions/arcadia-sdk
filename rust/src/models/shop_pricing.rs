use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShopPricing {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freeleech_token_base_price: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freeleech_token_discount_tiers: Option<Vec<models::FreeleechTokenDiscountTier>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promotion: Option<models::PromotionPricing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload_base_price_per_gb: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload_discount_tiers: Option<Vec<models::UploadDiscountTier>>,
}
