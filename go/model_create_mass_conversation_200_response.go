package arcadia

type CreateMassConversation200Response struct {
	Data        MassMessageResult `json:"data"`
	SideEffects []SideEffect      `json:"side_effects"`
}
