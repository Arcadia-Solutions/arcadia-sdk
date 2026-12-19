package arcadia

type FetchMissingPublicRatingsResponse struct {
	// the (external link, provider) rows created or reassigned to another provider, the provider never having been asked about the link
	CreatedRatingsAmount int64 `json:"created_ratings_amount"`
}
