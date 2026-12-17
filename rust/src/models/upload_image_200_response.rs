use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UploadImage200Response {
    pub data: models::UploadImageResponse,
    pub side_effects: Vec<models::SideEffect>,
}
