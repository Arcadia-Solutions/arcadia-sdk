use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UploadDiscountTier {
    pub discount_percent: i32,
    pub threshold_gb: i64,
}
