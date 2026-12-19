package arcadia

type PaginatedResultsUserSearchResult struct {
	Page       int32                                          `json:"page"`
	PageSize   int32                                          `json:"page_size"`
	Results    []PaginatedResultsUserSearchResultResultsInner `json:"results"`
	TotalItems int64                                          `json:"total_items"`
}
