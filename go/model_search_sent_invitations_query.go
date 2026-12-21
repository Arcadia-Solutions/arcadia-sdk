package arcadia

type SearchSentInvitationsQuery struct {
	InviterNotes           string                        `json:"inviter_notes"`
	OrderByColumn          InvitationSearchOrderByColumn `json:"order_by_column"`
	OrderByDirection       OrderByDirection              `json:"order_by_direction"`
	Page                   int32                         `json:"page"`
	PageSize               int32                         `json:"page_size"`
	ReceiverUsername       *string                       `json:"receiver_username,omitempty"`
	ShowForeignInvitations bool                          `json:"show_foreign_invitations"`
}
