package arcadia

import "time"

type UserWarning struct {
	Ban         bool       `json:"ban"`
	CreatedAt   time.Time  `json:"created_at"`
	CreatedById int32      `json:"created_by_id"`
	ExpiresAt   *time.Time `json:"expires_at,omitempty"`
	Id          int64      `json:"id"`
	Reason      string     `json:"reason"`
	RemovedAt   *time.Time `json:"removed_at,omitempty"`
	RemovedById *int32     `json:"removed_by_id,omitempty"`
	UserId      int32      `json:"user_id"`
}
