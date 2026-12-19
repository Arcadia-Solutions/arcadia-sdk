package arcadia

type CreateTwoFactorAuthenticationSecret200Response struct {
	Data        TwoFactorAuthenticationSecret `json:"data"`
	SideEffects []SideEffect                  `json:"side_effects"`
}
