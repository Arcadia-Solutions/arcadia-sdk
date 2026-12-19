package arcadia

type PaginatedResultsTitleGroupHierarchyLite struct {
	Page       int32                                                 `json:"page"`
	PageSize   int32                                                 `json:"page_size"`
	Results    []PaginatedResultsTitleGroupHierarchyLiteResultsInner `json:"results"`
	TotalItems int64                                                 `json:"total_items"`
}
