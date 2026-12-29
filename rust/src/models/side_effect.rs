use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SideEffect {
    SideEffectOneOf(Box<models::SideEffectOneOf>),
    SideEffectOneOf1(Box<models::SideEffectOneOf1>),
}

impl Default for SideEffect {
    fn default() -> Self {
        Self::SideEffectOneOf(Default::default())
    }
}
