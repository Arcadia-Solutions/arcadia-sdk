package arcadia

type PaginatedResultsTorrentHierarchyLite struct {
	Page       int32                                              `json:"page"`
	PageSize   int32                                              `json:"page_size"`
	Results    []PaginatedResultsTorrentHierarchyLiteResultsInner `json:"results"`
	TotalItems int64                                              `json:"total_items"`
}
