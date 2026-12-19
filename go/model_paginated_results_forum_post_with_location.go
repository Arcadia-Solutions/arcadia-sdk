package arcadia

type PaginatedResultsForumPostWithLocation struct {
	Page       int32                                               `json:"page"`
	PageSize   int32                                               `json:"page_size"`
	Results    []PaginatedResultsForumPostWithLocationResultsInner `json:"results"`
	TotalItems int64                                               `json:"total_items"`
}
