package arcadia

type PaginatedResultsArtistSubscription struct {
	Page       int32                                            `json:"page"`
	PageSize   int32                                            `json:"page_size"`
	Results    []PaginatedResultsArtistSubscriptionResultsInner `json:"results"`
	TotalItems int64                                            `json:"total_items"`
}
