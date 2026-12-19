package arcadia

import "time"

type PaginatedResultsForumThreadSubscriptionResultsInner struct {
	ForumSubCategoryId int32     `json:"forum_sub_category_id"`
	Id                 int64     `json:"id"`
	Name               string    `json:"name"`
	SubscribedAt       time.Time `json:"subscribed_at"`
}
