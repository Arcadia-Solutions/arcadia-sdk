package arcadia

import "time"

type ForumPost struct {
	Content       string    `json:"content"`
	CreatedAt     time.Time `json:"created_at"`
	CreatedById   int32     `json:"created_by_id"`
	ForumThreadId int64     `json:"forum_thread_id"`
	Id            int64     `json:"id"`
	Locked        bool      `json:"locked"`
	Sticky        bool      `json:"sticky"`
	UpdatedAt     time.Time `json:"updated_at"`
}
