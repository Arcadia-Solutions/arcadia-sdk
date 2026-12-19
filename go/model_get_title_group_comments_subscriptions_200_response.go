package arcadia

type GetTitleGroupCommentsSubscriptions200Response struct {
	Data        PaginatedResultsTitleGroupSubscription `json:"data"`
	SideEffects []SideEffect                           `json:"side_effects"`
}
