package arcadia

// ForumPostReactionUsers The users who used one emoji on one forum post.
type ForumPostReactionUsers struct {
	EmojiId int32 `json:"emoji_id"`
	// The real amount of reactions, which can be greater than `users.len()`.
	TotalAmount int64 `json:"total_amount"`
	// Capped at 100 entries, oldest reaction first.
	Users []UserLite `json:"users"`
}
