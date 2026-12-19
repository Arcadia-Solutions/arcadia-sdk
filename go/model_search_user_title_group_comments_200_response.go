package arcadia

type SearchUserTitleGroupComments200Response struct {
	Data        PaginatedResultsTitleGroupCommentWithLocation `json:"data"`
	SideEffects []SideEffect                                  `json:"side_effects"`
}
