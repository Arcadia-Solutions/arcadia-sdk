package arcadia

import "time"

type PaginatedResultsTitleGroupRatingHierarchyResultsInner struct {
	Comment   *string        `json:"comment,omitempty"`
	CreatedAt time.Time      `json:"created_at"`
	CreatedBy UserLiteAvatar `json:"created_by"`
	Id        int64          `json:"id"`
	Rating    int32          `json:"rating"`
	UpdatedAt time.Time      `json:"updated_at"`
}
