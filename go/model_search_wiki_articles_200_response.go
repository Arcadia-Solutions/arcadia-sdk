package arcadia

type SearchWikiArticles200Response struct {
	Data        PaginatedResultsWikiSearchResult `json:"data"`
	SideEffects []SideEffect                     `json:"side_effects"`
}
