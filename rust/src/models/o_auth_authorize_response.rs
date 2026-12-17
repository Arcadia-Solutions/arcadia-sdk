use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OAuthAuthorizeResponse {
    /// Where to send the browser: the client's redirect URI with a code, or with an error.
    pub redirect_url: String,
}
