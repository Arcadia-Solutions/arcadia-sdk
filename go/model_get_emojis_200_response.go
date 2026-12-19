package arcadia

type GetEmojis200Response struct {
	Data        []Emoji      `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
