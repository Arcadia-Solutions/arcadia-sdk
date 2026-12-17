use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedTitleGroupTag {
    pub id: i32,
    pub name: String,
    pub synonyms: Vec<String>,
}
