package arcadia

type EditEmoji200Response struct {
	Data        Emoji        `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
