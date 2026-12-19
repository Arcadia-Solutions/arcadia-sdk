package arcadia

type GetUser200Response struct {
	Data        PublicProfile `json:"data"`
	SideEffects []SideEffect  `json:"side_effects"`
}
