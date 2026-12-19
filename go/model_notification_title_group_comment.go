package arcadia

import "time"

type NotificationTitleGroupComment struct {
	CreatedAt  time.Time `json:"created_at"`
	Id         int64     `json:"id"`
	ReadStatus bool      `json:"read_status"`
	// exactly one of the comment and the rating is set
	TitleGroupCommentId *int64 `json:"title_group_comment_id,omitempty"`
	TitleGroupId        int32  `json:"title_group_id"`
	TitleGroupName      string `json:"title_group_name"`
	TitleGroupRatingId  *int64 `json:"title_group_rating_id,omitempty"`
}
