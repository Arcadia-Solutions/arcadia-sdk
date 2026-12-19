package arcadia

type SearchTitleGroupRatingsSiteWide200Response struct {
	Data        PaginatedResultsTitleGroupRatingWithTitleGroup `json:"data"`
	SideEffects []SideEffect                                   `json:"side_effects"`
}
