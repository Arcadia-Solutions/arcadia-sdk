package arcadia

type SearchTitleGroupTags200Response struct {
	Data        PaginatedResultsTitleGroupTagEnriched `json:"data"`
	SideEffects []SideEffect                          `json:"side_effects"`
}
