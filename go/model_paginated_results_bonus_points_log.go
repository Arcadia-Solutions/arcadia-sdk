package arcadia

type PaginatedResultsBonusPointsLog struct {
	Page       int32                                        `json:"page"`
	PageSize   int32                                        `json:"page_size"`
	Results    []PaginatedResultsBonusPointsLogResultsInner `json:"results"`
	TotalItems int64                                        `json:"total_items"`
}
