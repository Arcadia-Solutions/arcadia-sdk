use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchCollagesLiteQuery {
    pub name: String,
    pub results_amount: i32,
}
