use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserLite {
    pub banned: bool,
    pub id: i32,
    pub username: String,
    pub warned: bool,
}
