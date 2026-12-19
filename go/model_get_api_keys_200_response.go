package arcadia

type GetAPIKeys200Response struct {
	Data        []APIKey     `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
