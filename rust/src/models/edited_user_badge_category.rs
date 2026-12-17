use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedUserBadgeCategory {
    pub id: i32,
    pub name: String,
}
