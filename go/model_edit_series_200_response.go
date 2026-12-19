package arcadia

type EditSeries200Response struct {
	Data        Series       `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
