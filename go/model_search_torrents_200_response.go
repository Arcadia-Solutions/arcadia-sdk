package arcadia

type SearchTorrents200Response struct {
	Data        PaginatedResultsTitleGroupHierarchyLite `json:"data"`
	SideEffects []SideEffect                            `json:"side_effects"`
}
