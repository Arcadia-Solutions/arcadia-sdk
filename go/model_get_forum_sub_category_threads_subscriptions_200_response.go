package arcadia

type GetForumSubCategoryThreadsSubscriptions200Response struct {
	Data        PaginatedResultsForumSubCategorySubscription `json:"data"`
	SideEffects []SideEffect                                 `json:"side_effects"`
}
