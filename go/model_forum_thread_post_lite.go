package arcadia

import "time"

type ForumThreadPostLite struct {
	CreatedAt time.Time `json:"created_at"`
	CreatedBy UserLite  `json:"created_by"`
	Id        int64     `json:"id"`
	Name      string    `json:"name"`
	ThreadId  int64     `json:"thread_id"`
}
