package arcadia

import "time"

type PaginatedResultsInvitationHierarchyResultsInner struct {
	CreatedAt         time.Time       `json:"created_at"`
	ExpiresAt         time.Time       `json:"expires_at"`
	Id                int64           `json:"id"`
	InvitationKey     string          `json:"invitation_key"`
	InviterNotes      *string         `json:"inviter_notes,omitempty"`
	Message           string          `json:"message"`
	Receiver          *UserLiteAvatar `json:"receiver,omitempty"`
	ReceiverEmail     string          `json:"receiver_email"`
	Sender            *UserLiteAvatar `json:"sender,omitempty"`
	SenderId          int32           `json:"sender_id"`
	UserApplicationId *int64          `json:"user_application_id,omitempty"`
}
