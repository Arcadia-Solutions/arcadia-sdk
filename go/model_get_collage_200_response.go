package arcadia

type GetCollage200Response struct {
	Data        CollageEnriched `json:"data"`
	SideEffects []SideEffect    `json:"side_effects"`
}
