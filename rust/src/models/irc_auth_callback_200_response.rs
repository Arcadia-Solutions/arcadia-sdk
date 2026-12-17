use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct IrcAuthCallback200Response {
    pub data: models::IrcAuthResponse,
    pub side_effects: Vec<models::SideEffect>,
}
