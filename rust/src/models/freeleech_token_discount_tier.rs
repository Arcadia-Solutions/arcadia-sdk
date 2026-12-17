use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FreeleechTokenDiscountTier {
    pub discount_percent: i32,
    pub threshold: i32,
}
