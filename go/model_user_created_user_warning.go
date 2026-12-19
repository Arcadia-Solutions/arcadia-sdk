package arcadia

import "time"

type UserCreatedUserWarning struct {
	Ban       bool       `json:"ban"`
	ExpiresAt *time.Time `json:"expires_at,omitempty"`
	Reason    string     `json:"reason"`
	UserId    int32      `json:"user_id"`
}
