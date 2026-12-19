package arcadia

type GetForumThreadPostsSubscriptions200Response struct {
	Data        PaginatedResultsForumThreadSubscription `json:"data"`
	SideEffects []SideEffect                            `json:"side_effects"`
}
