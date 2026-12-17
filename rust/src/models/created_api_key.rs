use crate::models;
use serde::{Deserialize, Serialize};

/// An API key right after its creation, the only time its value is known to the user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreatedApiKey {
    pub api_key: models::ApiKey,
    pub value: String,
}
