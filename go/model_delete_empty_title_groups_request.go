package arcadia

import "time"

type DeleteEmptyTitleGroupsRequest struct {
	// Only delete title groups created at or after this date
	CreatedAfter *time.Time `json:"created_after,omitempty"`
	// Only delete title groups created strictly before this date
	CreatedBefore *time.Time `json:"created_before,omitempty"`
	// Only delete these title groups among the empty ones, all of them if not given
	TitleGroupIds []int32 `json:"title_group_ids,omitempty"`
}
