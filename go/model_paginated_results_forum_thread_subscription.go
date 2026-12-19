package arcadia

type PaginatedResultsForumThreadSubscription struct {
	Page       int32                                                 `json:"page"`
	PageSize   int32                                                 `json:"page_size"`
	Results    []PaginatedResultsForumThreadSubscriptionResultsInner `json:"results"`
	TotalItems int64                                                 `json:"total_items"`
}
