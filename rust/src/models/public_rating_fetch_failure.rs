use serde::{Deserialize, Serialize};

/// A rating a provider failed to answer with when it was refetched.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublicRatingFetchFailure {
    /// the message of the provider, or why it could not be asked
    pub error: String,
    pub external_link: String,
}
