use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SimilarTitleGroupsLink {
    pub group_1: i32,
    pub group_2: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}
