use serde::{Deserialize, Serialize};

/// How many title groups share an attribute value, such as a content type.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TitleGroupAttributeCountDataPoint {
    pub attribute_value: String,
    pub count: i64,
}
