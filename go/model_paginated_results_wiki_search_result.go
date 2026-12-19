package arcadia

type PaginatedResultsWikiSearchResult struct {
	Page       int32                                          `json:"page"`
	PageSize   int32                                          `json:"page_size"`
	Results    []PaginatedResultsWikiSearchResultResultsInner `json:"results"`
	TotalItems int64                                          `json:"total_items"`
}
