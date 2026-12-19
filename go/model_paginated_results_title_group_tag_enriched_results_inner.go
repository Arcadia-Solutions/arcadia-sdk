package arcadia

import "time"

type PaginatedResultsTitleGroupTagEnrichedResultsInner struct {
	CreatedAt      time.Time  `json:"created_at"`
	CreatedBy      UserLite   `json:"created_by"`
	DeletedAt      *time.Time `json:"deleted_at,omitempty"`
	DeletedBy      *UserLite  `json:"deleted_by,omitempty"`
	DeletionReason *string    `json:"deletion_reason,omitempty"`
	Id             int32      `json:"id"`
	Name           string     `json:"name"`
	Synonyms       []string   `json:"synonyms"`
	Uses           int32      `json:"uses"`
}
