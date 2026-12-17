use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedApiKey {
    pub name: String,
    pub scopes: Vec<models::ApiKeyScope>,
}
