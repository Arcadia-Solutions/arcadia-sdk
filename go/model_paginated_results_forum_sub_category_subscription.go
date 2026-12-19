package arcadia

type PaginatedResultsForumSubCategorySubscription struct {
	Page       int32                                                      `json:"page"`
	PageSize   int32                                                      `json:"page_size"`
	Results    []PaginatedResultsForumSubCategorySubscriptionResultsInner `json:"results"`
	TotalItems int64                                                      `json:"total_items"`
}
