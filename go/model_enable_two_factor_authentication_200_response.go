package arcadia

type EnableTwoFactorAuthentication200Response struct {
	Data        EnabledTwoFactorAuthentication `json:"data"`
	SideEffects []SideEffect                   `json:"side_effects"`
}
