use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SimilarTitleGroupLite {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    pub id: i32,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub original_release_date: Option<chrono::NaiveDate>,
}
