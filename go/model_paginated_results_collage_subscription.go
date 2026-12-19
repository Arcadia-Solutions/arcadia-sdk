package arcadia

type PaginatedResultsCollageSubscription struct {
	Page       int32                                             `json:"page"`
	PageSize   int32                                             `json:"page_size"`
	Results    []PaginatedResultsCollageSubscriptionResultsInner `json:"results"`
	TotalItems int64                                             `json:"total_items"`
}
