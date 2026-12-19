package arcadia

type ResetIRCPassword200Response struct {
	Data        IrcAccountResponse `json:"data"`
	SideEffects []SideEffect       `json:"side_effects"`
}
