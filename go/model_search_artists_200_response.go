package arcadia

type SearchArtists200Response struct {
	Data        PaginatedResultsArtistSearchResult `json:"data"`
	SideEffects []SideEffect                       `json:"side_effects"`
}
