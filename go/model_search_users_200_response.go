package arcadia

type SearchUsers200Response struct {
	Data        PaginatedResultsUserSearchResult `json:"data"`
	SideEffects []SideEffect                     `json:"side_effects"`
}
