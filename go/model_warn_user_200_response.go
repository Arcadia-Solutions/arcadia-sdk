package arcadia

type WarnUser200Response struct {
	Data        UserWarning  `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
