package arcadia

type PaginatedResultsTorrentActivityAndTitleGroup struct {
	Page       int32                                                      `json:"page"`
	PageSize   int32                                                      `json:"page_size"`
	Results    []PaginatedResultsTorrentActivityAndTitleGroupResultsInner `json:"results"`
	TotalItems int64                                                      `json:"total_items"`
}
