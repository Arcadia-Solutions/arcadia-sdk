use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RestoreTitleGroupTagRequest {
    pub id: i32,
}
