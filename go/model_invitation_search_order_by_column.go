package arcadia

type InvitationSearchOrderByColumn string

const (
	InvitationSearchOrderByColumnCreatedAt        InvitationSearchOrderByColumn = "created_at"
	InvitationSearchOrderByColumnReceiverUsername InvitationSearchOrderByColumn = "receiver_username"
	InvitationSearchOrderByColumnReceiverEmail    InvitationSearchOrderByColumn = "receiver_email"
	InvitationSearchOrderByColumnInviterUsername  InvitationSearchOrderByColumn = "inviter_username"
	InvitationSearchOrderByColumnInviterNotes     InvitationSearchOrderByColumn = "inviter_notes"
	InvitationSearchOrderByColumnExpiresAt        InvitationSearchOrderByColumn = "expires_at"
)
