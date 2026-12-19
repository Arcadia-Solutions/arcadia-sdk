package arcadia

type GetMe200Response struct {
	Data        Profile      `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
