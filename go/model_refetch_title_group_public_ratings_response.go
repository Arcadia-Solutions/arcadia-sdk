package arcadia

type RefetchTitleGroupPublicRatingsResponse struct {
	// the links whose provider failed, their stored rating, if any, is kept
	Failures []PublicRatingFetchFailure `json:"failures"`
	// every rating of the title group, including the ones refetched successfully
	PublicRatings []PublicRating `json:"public_ratings"`
}
