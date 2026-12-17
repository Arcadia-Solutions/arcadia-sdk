use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PromotionPricing {
    pub cost: i64,
    pub next_class_name: String,
    pub requirements_met: bool,
}
