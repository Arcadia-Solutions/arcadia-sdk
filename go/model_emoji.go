package arcadia

type Emoji struct {
	// Disabled emojis are hidden from the reaction picker, but existing reactions using them are still returned and counted.
	Enabled bool  `json:"enabled"`
	Id      int32 `json:"id"`
	// Seconds since the unix epoch of the last edit, used to build a cache busting image URL.
	ImageVersion int64  `json:"image_version"`
	Name         string `json:"name"`
	SortOrder    int32  `json:"sort_order"`
	// Set when the emoji is a unicode character, null when it is a stored image.
	UnicodeCharacter *string `json:"unicode_character,omitempty"`
}
