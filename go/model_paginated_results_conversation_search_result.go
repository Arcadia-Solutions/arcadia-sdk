package arcadia

type PaginatedResultsConversationSearchResult struct {
	Page       int32                                                  `json:"page"`
	PageSize   int32                                                  `json:"page_size"`
	Results    []PaginatedResultsConversationSearchResultResultsInner `json:"results"`
	TotalItems int64                                                  `json:"total_items"`
}
