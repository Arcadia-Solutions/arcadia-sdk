package arcadia

type SearchTitleGroupAppliedTags200Response struct {
	Data        PaginatedResultsTitleGroupAppliedTag `json:"data"`
	SideEffects []SideEffect                         `json:"side_effects"`
}
