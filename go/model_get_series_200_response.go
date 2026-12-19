package arcadia

type GetSeries200Response struct {
	Data        SeriesEnriched `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
