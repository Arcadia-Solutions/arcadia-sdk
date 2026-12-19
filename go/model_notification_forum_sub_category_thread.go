package arcadia

import "time"

type NotificationForumSubCategoryThread struct {
	CreatedAt            time.Time `json:"created_at"`
	ForumSubCategoryId   int32     `json:"forum_sub_category_id"`
	ForumSubCategoryName string    `json:"forum_sub_category_name"`
	ForumThreadId        int64     `json:"forum_thread_id"`
	ForumThreadName      string    `json:"forum_thread_name"`
	Id                   int64     `json:"id"`
	ReadStatus           bool      `json:"read_status"`
}
