package arcadia

type GetEmojisUsage200Response struct {
	Data        []EmojiUsage `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
