package arcadia

type CreateConversationMessage201Response struct {
	Data        ConversationMessage `json:"data"`
	SideEffects []SideEffect        `json:"side_effects"`
}
