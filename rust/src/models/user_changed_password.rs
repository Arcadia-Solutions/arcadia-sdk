use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserChangedPassword {
    pub current_password: String,
    pub new_password: String,
    pub new_password_verify: String,
}
