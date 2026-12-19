package arcadia

import "time"

type RelatedForumThread struct {
	CreatedAt     time.Time `json:"created_at"`
	ForumThreadId int64     `json:"forum_thread_id"`
	ThreadName    string    `json:"thread_name"`
}
