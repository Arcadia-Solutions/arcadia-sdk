package arcadia

type SeriesSearchResponse struct {
	Results    []SeriesSearchResult `json:"results"`
	TotalItems int64                `json:"total_items"`
}
