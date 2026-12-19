package arcadia

type Login200Response struct {
	Data        LoginResponse `json:"data"`
	SideEffects []SideEffect  `json:"side_effects"`
}
