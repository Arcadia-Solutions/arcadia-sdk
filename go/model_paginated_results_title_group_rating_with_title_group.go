package arcadia

type PaginatedResultsTitleGroupRatingWithTitleGroup struct {
	Page       int32                                                        `json:"page"`
	PageSize   int32                                                        `json:"page_size"`
	Results    []PaginatedResultsTitleGroupRatingWithTitleGroupResultsInner `json:"results"`
	TotalItems int64                                                        `json:"total_items"`
}
