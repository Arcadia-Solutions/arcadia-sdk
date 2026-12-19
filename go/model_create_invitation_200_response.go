package arcadia

type CreateInvitation200Response struct {
	Data        Invitation   `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
