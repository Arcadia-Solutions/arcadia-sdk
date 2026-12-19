package arcadia

type PaginatedResultsTitleGroupSubscription struct {
	Page       int32                                                `json:"page"`
	PageSize   int32                                                `json:"page_size"`
	Results    []PaginatedResultsTitleGroupSubscriptionResultsInner `json:"results"`
	TotalItems int64                                                `json:"total_items"`
}
