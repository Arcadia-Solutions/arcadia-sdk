package arcadia

type OAuthAuthorize200Response struct {
	Data        OAuthAuthorizeResponse `json:"data"`
	SideEffects []SideEffect           `json:"side_effects"`
}
