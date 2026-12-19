package arcadia

import "time"

type PaginatedResultsTitleGroupAppliedTagResultsInner struct {
	CreatedAt time.Time `json:"created_at"`
	CreatedBy UserLite  `json:"created_by"`
	TagId     int32     `json:"tag_id"`
	TagName   string    `json:"tag_name"`
	// `tags` holds every tag applied to the title group, `edition_groups` is always empty
	TitleGroup TitleGroupHierarchyLite `json:"title_group"`
	// amount of tags applied by `created_by` on any title group, within the requested time range
	UserAppliedTagsAmount int64 `json:"user_applied_tags_amount"`
}
