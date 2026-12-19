package arcadia

type SearchForum200Response struct {
	Data        PaginatedResultsForumSearchResult `json:"data"`
	SideEffects []SideEffect                      `json:"side_effects"`
}
