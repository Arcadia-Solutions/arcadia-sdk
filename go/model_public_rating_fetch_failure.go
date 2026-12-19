package arcadia

// PublicRatingFetchFailure A rating a provider failed to answer with when it was refetched.
type PublicRatingFetchFailure struct {
	// the message of the provider, or why it could not be asked
	Error        string `json:"error"`
	ExternalLink string `json:"external_link"`
}
