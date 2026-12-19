package arcadia

type SearchTitleGroupRatings200Response struct {
	Data        PaginatedResultsTitleGroupRatingHierarchy `json:"data"`
	SideEffects []SideEffect                              `json:"side_effects"`
}
