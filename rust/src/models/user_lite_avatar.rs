use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserLiteAvatar {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    pub banned: bool,
    pub class_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_title: Option<String>,
    pub id: i32,
    pub username: String,
    pub warned: bool,
}
