package arcadia

import (
	"context"
	"net/http"
)

// CreateInvitation sends POST /api/invitations
func (c *Client) CreateInvitation(ctx context.Context, sentInvitation SentInvitation) (*CreateInvitation200Response, error) {
	return sendJSON[*CreateInvitation200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/invitations",
		body:   sentInvitation,
	})
}

// SearchSentInvitationsParams holds the query parameters of SearchSentInvitations
type SearchSentInvitationsParams struct {
	ReceiverUsername       *string
	InviterNotes           string
	Page                   int32
	PageSize               int32
	OrderByColumn          InvitationSearchOrderByColumn
	OrderByDirection       OrderByDirection
	ShowForeignInvitations bool
}

// SearchSentInvitations sends GET /api/invitations
func (c *Client) SearchSentInvitations(ctx context.Context, params SearchSentInvitationsParams) (*SearchSentInvitations200Response, error) {
	return sendJSON[*SearchSentInvitations200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/invitations",
		query: []param{
			{"receiver_username", params.ReceiverUsername},
			{"inviter_notes", params.InviterNotes},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"show_foreign_invitations", params.ShowForeignInvitations},
		},
	})
}
