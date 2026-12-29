use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SideEffectOneOf {
    pub amount: i64,
    pub r#type: Type,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Type {
    #[default]
    #[serde(rename = "bonus_points")]
    BonusPoints,
}
