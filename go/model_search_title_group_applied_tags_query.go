package arcadia

import "time"

type SearchTitleGroupAppliedTagsQuery struct {
	ContentType *ContentType `json:"content_type,omitempty"`
	// when true, only the tags applied by a user who did not create the title group are returned
	ExcludeTitleGroupCreator bool                              `json:"exclude_title_group_creator"`
	OrderByColumn            TitleGroupAppliedTagOrderByColumn `json:"order_by_column"`
	OrderByDirection         OrderByDirection                  `json:"order_by_direction"`
	Page                     int32                             `json:"page"`
	PageSize                 int32                             `json:"page_size"`
	// exact name of the tag
	TagName *string `json:"tag_name,omitempty"`
	// partial name of the title group
	TitleGroupName *string `json:"title_group_name,omitempty"`
	// start of the time range used to compute `user_applied_tags_amount`, does not filter the results
	UserAppliedTagsAfter *time.Time `json:"user_applied_tags_after,omitempty"`
	// end of the time range used to compute `user_applied_tags_amount`, does not filter the results
	UserAppliedTagsBefore *time.Time `json:"user_applied_tags_before,omitempty"`
	// partial username of the user who applied the tag
	Username *string `json:"username,omitempty"`
}
