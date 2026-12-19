package arcadia

import "time"

type ForumPoll struct {
	CreatedAt     time.Time `json:"created_at"`
	CreatedById   int32     `json:"created_by_id"`
	ForumThreadId int64     `json:"forum_thread_id"`
	Id            int64     `json:"id"`
	Question      string    `json:"question"`
}
