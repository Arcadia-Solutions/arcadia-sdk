package arcadia

type CreateConversation200Response struct {
	Data        Conversation `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
