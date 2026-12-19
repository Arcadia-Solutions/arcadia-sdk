package arcadia

type EmojiUsage struct {
	EmojiId         int32 `json:"emoji_id"`
	ReactionsAmount int64 `json:"reactions_amount"`
}
