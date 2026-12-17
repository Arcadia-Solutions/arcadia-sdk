use crate::models;
use serde::{Deserialize, Serialize};

/// The attributes of an edition group that depend on the content type of its title group
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EditionGroupDetails {
    EditionGroupDetailsOneOf(Box<models::EditionGroupDetailsOneOf>),
    EditionGroupDetailsOneOf1(Box<models::EditionGroupDetailsOneOf1>),
    EditionGroupDetailsOneOf2(Box<models::EditionGroupDetailsOneOf2>),
    EditionGroupDetailsOneOf3(Box<models::EditionGroupDetailsOneOf3>),
    EditionGroupDetailsOneOf4(Box<models::EditionGroupDetailsOneOf4>),
    EditionGroupDetailsOneOf5(Box<models::EditionGroupDetailsOneOf5>),
    EditionGroupDetailsOneOf6(Box<models::EditionGroupDetailsOneOf6>),
    EditionGroupDetailsOneOf7(Box<models::EditionGroupDetailsOneOf7>),
    EditionGroupDetailsOneOf8(Box<models::EditionGroupDetailsOneOf8>),
}

impl Default for EditionGroupDetails {
    fn default() -> Self {
        Self::EditionGroupDetailsOneOf(Default::default())
    }
}
