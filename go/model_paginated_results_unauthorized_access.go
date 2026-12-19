package arcadia

type PaginatedResultsUnauthorizedAccess struct {
	Page       int32                                            `json:"page"`
	PageSize   int32                                            `json:"page_size"`
	Results    []PaginatedResultsUnauthorizedAccessResultsInner `json:"results"`
	TotalItems int64                                            `json:"total_items"`
}
