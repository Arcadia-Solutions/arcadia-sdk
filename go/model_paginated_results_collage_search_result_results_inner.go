package arcadia

import "time"

type PaginatedResultsCollageSearchResultResultsInner struct {
	Category      CollageCategory `json:"category"`
	Cover         *string         `json:"cover,omitempty"`
	CreatedAt     time.Time       `json:"created_at"`
	CreatedBy     UserLite        `json:"created_by"`
	CreatedById   int32           `json:"created_by_id"`
	Description   string          `json:"description"`
	EntriesAmount int64           `json:"entries_amount"`
	Id            int64           `json:"id"`
	LastEntryAt   time.Time       `json:"last_entry_at"`
	Name          string          `json:"name"`
	Tags          []string        `json:"tags"`
}
