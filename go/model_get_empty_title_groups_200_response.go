package arcadia

type GetEmptyTitleGroups200Response struct {
	Data        EmptyTitleGroupsResponse `json:"data"`
	SideEffects []SideEffect             `json:"side_effects"`
}
