package arcadia

type GetArtist200Response struct {
	Data        ArtistEnriched `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
