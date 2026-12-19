package arcadia

type SearchArtistsLite200Response struct {
	Data        []ArtistLite `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
