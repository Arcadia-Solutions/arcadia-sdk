package arcadia

import "time"

// InviteInfo the invitation through which a user joined, as shown on their profile
type InviteInfo struct {
	CreatedAt       time.Time        `json:"created_at"`
	ExpiresAt       time.Time        `json:"expires_at"`
	Id              int64            `json:"id"`
	InviterNotes    *string          `json:"inviter_notes,omitempty"`
	Message         string           `json:"message"`
	ReceiverEmail   string           `json:"receiver_email"`
	Sender          UserLite         `json:"sender"`
	UserApplication *UserApplication `json:"user_application,omitempty"`
}
