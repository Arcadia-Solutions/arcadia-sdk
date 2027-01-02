use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedMasterGroup {
    pub external_links: Vec<String>,
    pub id: i32,
    pub name: String,
}
