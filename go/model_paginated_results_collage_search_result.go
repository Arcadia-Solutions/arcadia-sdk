package arcadia

type PaginatedResultsCollageSearchResult struct {
	Page       int32                                             `json:"page"`
	PageSize   int32                                             `json:"page_size"`
	Results    []PaginatedResultsCollageSearchResultResultsInner `json:"results"`
	TotalItems int64                                             `json:"total_items"`
}
