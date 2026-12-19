package arcadia

type PaginatedResultsUserEditChangeLogResult struct {
	Page       int32                                                 `json:"page"`
	PageSize   int32                                                 `json:"page_size"`
	Results    []PaginatedResultsUserEditChangeLogResultResultsInner `json:"results"`
	TotalItems int64                                                 `json:"total_items"`
}
