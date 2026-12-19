package arcadia

type SearchTitleGroupTagsLite200Response struct {
	Data        PaginatedResultsTitleGroupTagLite `json:"data"`
	SideEffects []SideEffect                      `json:"side_effects"`
}
