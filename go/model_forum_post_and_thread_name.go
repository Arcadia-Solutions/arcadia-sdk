package arcadia

import "time"

type ForumPostAndThreadName struct {
	Content         string    `json:"content"`
	CreatedAt       time.Time `json:"created_at"`
	CreatedById     int32     `json:"created_by_id"`
	ForumThreadId   int64     `json:"forum_thread_id"`
	ForumThreadName string    `json:"forum_thread_name"`
	Id              int64     `json:"id"`
	Sticky          bool      `json:"sticky"`
	UpdatedAt       time.Time `json:"updated_at"`
}
