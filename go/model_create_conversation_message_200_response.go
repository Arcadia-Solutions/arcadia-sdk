package arcadia

type CreateConversationMessage200Response struct {
	Data        ConversationMessage `json:"data"`
	SideEffects []SideEffect        `json:"side_effects"`
}
