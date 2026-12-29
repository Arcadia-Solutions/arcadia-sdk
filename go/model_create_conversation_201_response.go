package arcadia

type CreateConversation201Response struct {
	Data        Conversation `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
