use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedTitleGroupRating {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    pub rating: i32,
}
