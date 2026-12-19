package arcadia

type CreateArtists201Response struct {
	Data        []Artist     `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
