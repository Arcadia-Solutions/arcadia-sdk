use serde::{Deserialize, Serialize};

/// Answered to a registration, without the password hash, passkey and other private columns of the user.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RegisteredUser {
    pub email: String,
    /// whether the user has to follow the link sent to their email before logging in
    pub email_confirmation_required: bool,
    pub id: i32,
    pub username: String,
}
