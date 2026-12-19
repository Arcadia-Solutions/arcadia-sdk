package arcadia

type PaginatedResultsTitleGroupCommentWithLocation struct {
	Page       int32                                                       `json:"page"`
	PageSize   int32                                                       `json:"page_size"`
	Results    []PaginatedResultsTitleGroupCommentWithLocationResultsInner `json:"results"`
	TotalItems int64                                                       `json:"total_items"`
}
