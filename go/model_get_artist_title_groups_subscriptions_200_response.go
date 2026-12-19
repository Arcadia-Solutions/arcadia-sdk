package arcadia

type GetArtistTitleGroupsSubscriptions200Response struct {
	Data        PaginatedResultsArtistSubscription `json:"data"`
	SideEffects []SideEffect                       `json:"side_effects"`
}
