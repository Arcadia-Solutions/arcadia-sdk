use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RefetchTitleGroupPublicRatingsResponse {
    /// the links whose provider failed, their stored rating, if any, is kept
    pub failures: Vec<models::PublicRatingFetchFailure>,
    /// every rating of the title group, including the ones refetched successfully
    pub public_ratings: Vec<models::PublicRating>,
}
