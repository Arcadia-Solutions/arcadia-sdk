package arcadia

type SearchConversations200Response struct {
	Data        PaginatedResultsConversationSearchResult `json:"data"`
	SideEffects []SideEffect                             `json:"side_effects"`
}
