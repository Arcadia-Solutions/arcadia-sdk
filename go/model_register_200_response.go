package arcadia

type Register200Response struct {
	Data        RegisteredUser `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
