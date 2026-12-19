package arcadia

type SearchForumPosts200Response struct {
	Data        PaginatedResultsForumPostWithLocation `json:"data"`
	SideEffects []SideEffect                          `json:"side_effects"`
}
