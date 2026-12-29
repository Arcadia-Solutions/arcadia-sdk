package arcadia

type CreateInvitation201Response struct {
	Data        Invitation   `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
