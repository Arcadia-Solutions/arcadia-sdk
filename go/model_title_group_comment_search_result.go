package arcadia

import "time"

type TitleGroupCommentSearchResult struct {
	Content        string    `json:"content"`
	CreatedAt      time.Time `json:"created_at"`
	CreatedBy      UserLite  `json:"created_by"`
	Id             int64     `json:"id"`
	TitleGroupId   int32     `json:"title_group_id"`
	TitleGroupName string    `json:"title_group_name"`
}
