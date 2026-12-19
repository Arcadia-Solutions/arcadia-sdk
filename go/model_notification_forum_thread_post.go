package arcadia

import "time"

type NotificationForumThreadPost struct {
	CreatedAt       time.Time `json:"created_at"`
	ForumPostId     int64     `json:"forum_post_id"`
	ForumThreadId   int64     `json:"forum_thread_id"`
	ForumThreadName string    `json:"forum_thread_name"`
	Id              int64     `json:"id"`
	ReadStatus      bool      `json:"read_status"`
}
