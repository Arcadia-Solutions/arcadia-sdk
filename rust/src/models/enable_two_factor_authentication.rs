use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EnableTwoFactorAuthentication {
    /// current code of the TOTP app, proving it was set up with the secret
    pub code: String,
    /// secret returned by the creation endpoint
    pub secret: String,
}
