use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UserBadgeCriteria {
    UserBadgeCriteriaOneOf(Box<models::UserBadgeCriteriaOneOf>),
    UserBadgeCriteriaOneOf1(Box<models::UserBadgeCriteriaOneOf1>),
    UserBadgeCriteriaOneOf2(Box<models::UserBadgeCriteriaOneOf2>),
    UserBadgeCriteriaOneOf3(Box<models::UserBadgeCriteriaOneOf3>),
    UserBadgeCriteriaOneOf4(Box<models::UserBadgeCriteriaOneOf4>),
    UserBadgeCriteriaOneOf5(Box<models::UserBadgeCriteriaOneOf5>),
}

impl Default for UserBadgeCriteria {
    fn default() -> Self {
        Self::UserBadgeCriteriaOneOf(Default::default())
    }
}
