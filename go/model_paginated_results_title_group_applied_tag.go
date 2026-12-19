package arcadia

type PaginatedResultsTitleGroupAppliedTag struct {
	Page       int32                                              `json:"page"`
	PageSize   int32                                              `json:"page_size"`
	Results    []PaginatedResultsTitleGroupAppliedTagResultsInner `json:"results"`
	TotalItems int64                                              `json:"total_items"`
}
