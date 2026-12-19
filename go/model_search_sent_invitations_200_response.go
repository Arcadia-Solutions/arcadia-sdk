package arcadia

type SearchSentInvitations200Response struct {
	Data        PaginatedResultsInvitationHierarchy `json:"data"`
	SideEffects []SideEffect                        `json:"side_effects"`
}
