use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OAuthAuthorize {
    /// Query string of the authorization request, as the frontend authorize page received it.
    pub authorization_query: String,
}
