package arcadia

import "time"

type Series struct {
	Banners     []string  `json:"banners,omitempty"`
	Covers      []string  `json:"covers"`
	CreatedAt   time.Time `json:"created_at"`
	CreatedById int32     `json:"created_by_id"`
	Description string    `json:"description"`
	Id          int64     `json:"id"`
	Name        string    `json:"name"`
	Tags        []string  `json:"tags"`
	UpdatedAt   time.Time `json:"updated_at"`
}
