package arcadia

type SearchSeries200Response struct {
	Data        SeriesSearchResponse `json:"data"`
	SideEffects []SideEffect         `json:"side_effects"`
}
