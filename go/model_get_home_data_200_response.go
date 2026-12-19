package arcadia

type GetHomeData200Response struct {
	Data        HomePage     `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
