package arcadia

type GetPublicArcadiaSettings200Response struct {
	Data        PublicArcadiaSettings `json:"data"`
	SideEffects []SideEffect          `json:"side_effects"`
}
