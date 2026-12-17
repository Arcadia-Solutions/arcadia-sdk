use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditionGroupDetailsOneOf8 {
    pub content_type: ContentType,
}

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ContentType {
    #[default]
    #[serde(rename = "collection")]
    Collection,
}
