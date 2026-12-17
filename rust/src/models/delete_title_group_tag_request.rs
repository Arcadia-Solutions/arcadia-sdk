use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeleteTitleGroupTagRequest {
    pub deletion_reason: String,
    pub id: i32,
}
