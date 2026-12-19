package arcadia

type GetCollageSubscriptions200Response struct {
	Data        PaginatedResultsCollageSubscription `json:"data"`
	SideEffects []SideEffect                        `json:"side_effects"`
}
