use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserResetPassword {
    pub new_password: String,
    pub new_password_verify: String,
    pub token: String,
}
