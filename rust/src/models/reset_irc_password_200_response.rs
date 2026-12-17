use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResetIrcPassword200Response {
    pub data: models::IrcAccountResponse,
    pub side_effects: Vec<models::SideEffect>,
}
