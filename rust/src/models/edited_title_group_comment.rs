use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedTitleGroupComment {
    pub content: String,
    pub locked: bool,
}
