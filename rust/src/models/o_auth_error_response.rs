use serde::{Deserialize, Serialize};

/// An OAuth2 error answer, shaped as `{error}`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OAuthErrorResponse {
    pub error: String,
}
