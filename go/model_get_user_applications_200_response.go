package arcadia

type GetUserApplications200Response struct {
	Data        PaginatedResultsUserApplicationHierarchy `json:"data"`
	SideEffects []SideEffect                             `json:"side_effects"`
}
