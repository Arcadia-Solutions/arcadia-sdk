package arcadia

type PaginatedResultsForumPostHierarchy struct {
	Page       int32                                            `json:"page"`
	PageSize   int32                                            `json:"page_size"`
	Results    []PaginatedResultsForumPostHierarchyResultsInner `json:"results"`
	TotalItems int64                                            `json:"total_items"`
}
