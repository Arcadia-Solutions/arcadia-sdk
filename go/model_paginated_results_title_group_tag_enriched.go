package arcadia

type PaginatedResultsTitleGroupTagEnriched struct {
	Page       int32                                               `json:"page"`
	PageSize   int32                                               `json:"page_size"`
	Results    []PaginatedResultsTitleGroupTagEnrichedResultsInner `json:"results"`
	TotalItems int64                                               `json:"total_items"`
}
