package arcadia

type PaginatedResultsTorrentActivityAndUser struct {
	Page       int32                                                `json:"page"`
	PageSize   int32                                                `json:"page_size"`
	Results    []PaginatedResultsTorrentActivityAndUserResultsInner `json:"results"`
	TotalItems int64                                                `json:"total_items"`
}
