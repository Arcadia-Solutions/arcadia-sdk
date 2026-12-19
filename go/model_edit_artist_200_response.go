package arcadia

type EditArtist200Response struct {
	Data        Artist       `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
