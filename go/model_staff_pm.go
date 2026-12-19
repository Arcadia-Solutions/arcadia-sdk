package arcadia

import "time"

type StaffPm struct {
	CreatedAt   time.Time `json:"created_at"`
	CreatedById int32     `json:"created_by_id"`
	Id          int64     `json:"id"`
	Resolved    bool      `json:"resolved"`
	Subject     string    `json:"subject"`
}
