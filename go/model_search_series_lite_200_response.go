package arcadia

type SearchSeriesLite200Response struct {
	Data        []SeriesLite `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
