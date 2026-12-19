package arcadia

type CreateGift200Response struct {
	Data        Gift         `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
