use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OAuthAuthorize200Response {
    pub data: models::OAuthAuthorizeResponse,
    pub side_effects: Vec<models::SideEffect>,
}
