package arcadia

type CreateMassGift201Response struct {
	Data        MassGiftResult `json:"data"`
	SideEffects []SideEffect   `json:"side_effects"`
}
