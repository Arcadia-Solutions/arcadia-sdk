package arcadia

import "time"

// PaginatedResultsTitleGroupRatingWithTitleGroupResultsInner A rating displayed outside of its title group.
type PaginatedResultsTitleGroupRatingWithTitleGroupResultsInner struct {
	Comment    *string                 `json:"comment,omitempty"`
	CreatedAt  time.Time               `json:"created_at"`
	CreatedBy  UserLite                `json:"created_by"`
	Id         int64                   `json:"id"`
	Rating     int32                   `json:"rating"`
	TitleGroup TitleGroupHierarchyLite `json:"title_group"`
	UpdatedAt  time.Time               `json:"updated_at"`
}
