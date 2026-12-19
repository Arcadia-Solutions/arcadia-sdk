package arcadia

type PaginatedResultsTitleGroupCommentSearchResult struct {
	Page       int32                                                       `json:"page"`
	PageSize   int32                                                       `json:"page_size"`
	Results    []PaginatedResultsTitleGroupCommentSearchResultResultsInner `json:"results"`
	TotalItems int64                                                       `json:"total_items"`
}
