use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetUploadInformation200Response {
    pub data: models::UploadInformation,
    pub side_effects: Vec<models::SideEffect>,
}
