package arcadia

type PaginatedResultsTitleGroupTagLite struct {
	Page       int32                                           `json:"page"`
	PageSize   int32                                           `json:"page_size"`
	Results    []PaginatedResultsTitleGroupTagLiteResultsInner `json:"results"`
	TotalItems int64                                           `json:"total_items"`
}
