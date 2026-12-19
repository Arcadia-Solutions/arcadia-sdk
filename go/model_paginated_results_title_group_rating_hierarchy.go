package arcadia

type PaginatedResultsTitleGroupRatingHierarchy struct {
	Page       int32                                                   `json:"page"`
	PageSize   int32                                                   `json:"page_size"`
	Results    []PaginatedResultsTitleGroupRatingHierarchyResultsInner `json:"results"`
	TotalItems int64                                                   `json:"total_items"`
}
