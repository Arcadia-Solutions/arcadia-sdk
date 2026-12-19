package arcadia

import "time"

type MasterGroup struct {
	CreatedAt   time.Time `json:"created_at"`
	CreatedById int32     `json:"created_by_id"`
	Id          int32     `json:"id"`
	Name        *string   `json:"name,omitempty"`
	UpdatedAt   time.Time `json:"updated_at"`
}
