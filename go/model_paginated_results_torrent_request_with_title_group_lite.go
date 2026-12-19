package arcadia

type PaginatedResultsTorrentRequestWithTitleGroupLite struct {
	Page       int32                                                          `json:"page"`
	PageSize   int32                                                          `json:"page_size"`
	Results    []PaginatedResultsTorrentRequestWithTitleGroupLiteResultsInner `json:"results"`
	TotalItems int64                                                          `json:"total_items"`
}
