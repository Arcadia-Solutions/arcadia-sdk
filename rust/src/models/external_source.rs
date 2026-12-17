use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ExternalSource {
    pub id: String,
    pub placeholder: String,
    /// The websites the source accepts links from, each with the content types it supports. The interface shows the input for any content type supported by at least one of them, and lists them next to it once the source holds more than one.
    pub sources: std::collections::HashMap<String, Vec<models::ContentType>>,
}
