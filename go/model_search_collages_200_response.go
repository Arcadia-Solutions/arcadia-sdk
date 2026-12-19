package arcadia

type SearchCollages200Response struct {
	Data        PaginatedResultsCollageSearchResult `json:"data"`
	SideEffects []SideEffect                        `json:"side_effects"`
}
