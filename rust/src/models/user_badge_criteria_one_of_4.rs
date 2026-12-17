use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserBadgeCriteriaOneOf4 {
    pub minimum_account_age_in_days: i32,
    pub r#type: Type,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Type {
    #[default]
    #[serde(rename = "account_age")]
    AccountAge,
}
