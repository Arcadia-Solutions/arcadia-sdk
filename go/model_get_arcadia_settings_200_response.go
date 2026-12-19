package arcadia

type GetArcadiaSettings200Response struct {
	Data        ArcadiaSettings `json:"data"`
	SideEffects []SideEffect    `json:"side_effects"`
}
