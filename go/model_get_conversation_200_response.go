package arcadia

type GetConversation200Response struct {
	Data        ConversationHierarchy `json:"data"`
	SideEffects []SideEffect          `json:"side_effects"`
}
