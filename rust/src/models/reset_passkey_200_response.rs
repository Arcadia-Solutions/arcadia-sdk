use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResetPasskey200Response {
    pub data: models::ResetPasskeyResponse,
    pub side_effects: Vec<models::SideEffect>,
}
