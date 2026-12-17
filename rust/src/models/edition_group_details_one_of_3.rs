use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditionGroupDetailsOneOf3 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalogue_number: Option<String>,
    pub content_type: ContentType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_label: Option<String>,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ContentType {
    #[default]
    #[serde(rename = "music")]
    Music,
}
