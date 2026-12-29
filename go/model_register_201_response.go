package arcadia

type Register201Response struct {
	Data        RegisteredUser `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
