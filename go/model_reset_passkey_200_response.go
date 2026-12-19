package arcadia

type ResetPasskey200Response struct {
	Data        ResetPasskeyResponse `json:"data"`
	SideEffects []SideEffect         `json:"side_effects"`
}
