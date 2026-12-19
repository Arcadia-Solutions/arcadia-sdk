package arcadia

// ContentReaction One emoji used on one piece of content, with its count.
type ContentReaction struct {
	Amount                int64   `json:"amount"`
	EmojiId               int32   `json:"emoji_id"`
	EmojiImageVersion     int64   `json:"emoji_image_version"`
	EmojiName             string  `json:"emoji_name"`
	EmojiUnicodeCharacter *string `json:"emoji_unicode_character,omitempty"`
	ReactedByCurrentUser  bool    `json:"reacted_by_current_user"`
}
