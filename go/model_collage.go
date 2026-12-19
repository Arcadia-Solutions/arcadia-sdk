package arcadia

import "time"

type Collage struct {
	Category    CollageCategory `json:"category"`
	Cover       *string         `json:"cover,omitempty"`
	CreatedAt   time.Time       `json:"created_at"`
	CreatedById int32           `json:"created_by_id"`
	Description string          `json:"description"`
	Id          int64           `json:"id"`
	Name        string          `json:"name"`
	Tags        []string        `json:"tags"`
}
