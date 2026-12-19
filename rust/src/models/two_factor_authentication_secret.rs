use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TwoFactorAuthenticationSecret {
    /// otpauth URL of the secret, shown as a QR code for the TOTP apps to scan
    pub otpauth_url: String,
    /// base32 secret, for the TOTP apps that cannot scan the QR code
    pub secret: String,
}
