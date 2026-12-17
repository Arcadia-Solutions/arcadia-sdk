use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BuyFreeleechTokensRequest {
    pub quantity: i32,
}
