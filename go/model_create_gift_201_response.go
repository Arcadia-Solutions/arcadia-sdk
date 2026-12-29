package arcadia

type CreateGift201Response struct {
	Data        Gift         `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
