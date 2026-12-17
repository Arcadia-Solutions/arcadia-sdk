use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Register {
    pub email: String,
    pub password: String,
    pub password_verify: String,
    pub username: String,
}
