use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetUserSettings200Response {
    pub data: models::UserSettingsResponse,
    pub side_effects: Vec<models::SideEffect>,
}
