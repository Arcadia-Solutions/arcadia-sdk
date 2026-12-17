use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetEmojis200Response {
    pub data: Vec<models::Emoji>,
    pub side_effects: Vec<models::SideEffect>,
}
