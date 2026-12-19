package arcadia

type GetForumThreadPosts200Response struct {
	Data        PaginatedResultsForumPostHierarchy `json:"data"`
	SideEffects []SideEffect                       `json:"side_effects"`
}
