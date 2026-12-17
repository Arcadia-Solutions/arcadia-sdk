use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FetchMissingPublicRatingsResponse {
    /// the (external link, provider) rows created or reassigned to another provider, the provider never having been asked about the link
    pub created_ratings_amount: i64,
}
