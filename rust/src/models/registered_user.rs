use serde::{Deserialize, Serialize};

/// Answered to a registration, without the password hash, passkey and other private columns of the user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RegisteredUser {
    pub email: String,
    pub id: i32,
    pub username: String,
}
