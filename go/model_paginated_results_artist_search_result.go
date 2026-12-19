package arcadia

type PaginatedResultsArtistSearchResult struct {
	Page       int32                                            `json:"page"`
	PageSize   int32                                            `json:"page_size"`
	Results    []PaginatedResultsArtistSearchResultResultsInner `json:"results"`
	TotalItems int64                                            `json:"total_items"`
}
