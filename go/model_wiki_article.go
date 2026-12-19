package arcadia

import "time"

type WikiArticle struct {
	Body        string    `json:"body"`
	CreatedAt   time.Time `json:"created_at"`
	CreatedById int32     `json:"created_by_id"`
	Id          int64     `json:"id"`
	Title       string    `json:"title"`
	UpdatedAt   time.Time `json:"updated_at"`
	UpdatedById int32     `json:"updated_by_id"`
}
