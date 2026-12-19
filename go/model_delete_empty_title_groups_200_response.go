package arcadia

type DeleteEmptyTitleGroups200Response struct {
	Data        DeleteEmptyTitleGroupsResponse `json:"data"`
	SideEffects []SideEffect                   `json:"side_effects"`
}
