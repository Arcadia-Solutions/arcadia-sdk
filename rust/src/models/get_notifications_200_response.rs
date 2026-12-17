use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetNotifications200Response {
    pub data: models::Notifications,
    pub side_effects: Vec<models::SideEffect>,
}
