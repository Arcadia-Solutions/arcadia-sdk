package arcadia

type SearchTitleGroupComments200Response struct {
	Data        PaginatedResultsTitleGroupCommentSearchResult `json:"data"`
	SideEffects []SideEffect                                  `json:"side_effects"`
}
