package arcadia

import "time"

// TitleGroupCollage a collage containing a given title group, with the user who added it there
type TitleGroupCollage struct {
	AddedBy       UserLite        `json:"added_by"`
	Category      CollageCategory `json:"category"`
	Cover         *string         `json:"cover,omitempty"`
	CreatedAt     time.Time       `json:"created_at"`
	Description   string          `json:"description"`
	EntriesAmount int64           `json:"entries_amount"`
	Id            int64           `json:"id"`
	LastEntryAt   time.Time       `json:"last_entry_at"`
	Name          string          `json:"name"`
	Tags          []string        `json:"tags"`
}
