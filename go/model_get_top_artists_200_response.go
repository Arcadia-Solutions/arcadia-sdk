package arcadia

type GetTopArtists200Response struct {
	Data        []TopArtist  `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
