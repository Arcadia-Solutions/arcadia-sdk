use crate::models;
use serde::{Deserialize, Serialize};

/// The columns of the attributes that only exist for some content types, as sent by the client
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditionGroupAttributes {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_format: Option<models::BookFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalogue_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isbn_13: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_label: Option<String>,
}
