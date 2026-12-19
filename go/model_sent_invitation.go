package arcadia

type SentInvitation struct {
	InviterNotes      *string `json:"inviter_notes,omitempty"`
	Message           string  `json:"message"`
	ReceiverEmail     string  `json:"receiver_email"`
	UserApplicationId *int64  `json:"user_application_id,omitempty"`
}
