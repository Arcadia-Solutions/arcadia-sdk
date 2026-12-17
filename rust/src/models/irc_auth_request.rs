use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct IrcAuthRequest {
    #[serde(rename = "accountName")]
    pub account_name: String,
    pub passphrase: String,
}
