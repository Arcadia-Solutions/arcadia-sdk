use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedUser {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    /// required to change the email, as it is where account recovery is sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_password: Option<String>,
    pub description: String,
    pub email: String,
}
