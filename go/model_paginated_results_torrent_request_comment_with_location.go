package arcadia

type PaginatedResultsTorrentRequestCommentWithLocation struct {
	Page       int32                                                           `json:"page"`
	PageSize   int32                                                           `json:"page_size"`
	Results    []PaginatedResultsTorrentRequestCommentWithLocationResultsInner `json:"results"`
	TotalItems int64                                                           `json:"total_items"`
}
