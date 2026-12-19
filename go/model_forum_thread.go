package arcadia

import "time"

type ForumThread struct {
	CreatedAt          time.Time `json:"created_at"`
	CreatedById        int32     `json:"created_by_id"`
	ForumSubCategoryId int32     `json:"forum_sub_category_id"`
	Id                 int64     `json:"id"`
	// only stops new replies in the thread, its author can still edit it
	Locked      bool   `json:"locked"`
	Name        string `json:"name"`
	Pinned      bool   `json:"pinned"`
	PostsAmount int64  `json:"posts_amount"`
	ViewsCount  int64  `json:"views_count"`
}
