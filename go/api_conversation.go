package arcadia

import (
	"context"
	"net/http"
)

// CreateConversation sends POST /api/conversations
func (c *Client) CreateConversation(ctx context.Context, userCreatedConversation UserCreatedConversation) (*CreateConversation200Response, error) {
	return sendJSON[*CreateConversation200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/conversations",
		body:   userCreatedConversation,
	})
}

// CreateConversationMessage sends POST /api/conversations/messages
func (c *Client) CreateConversationMessage(ctx context.Context, userCreatedConversationMessage UserCreatedConversationMessage) (*CreateConversationMessage200Response, error) {
	return sendJSON[*CreateConversationMessage200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/conversations/messages",
		body:   userCreatedConversationMessage,
	})
}

// CreateMassConversation sends POST /api/conversations/mass
func (c *Client) CreateMassConversation(ctx context.Context, massMessageRequest MassMessageRequest) (*CreateMassConversation200Response, error) {
	return sendJSON[*CreateMassConversation200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/conversations/mass",
		body:   massMessageRequest,
	})
}

// GetConversationParams holds the query parameters of GetConversation
type GetConversationParams struct {
	Id int64
}

// GetConversation sends GET /api/conversations
func (c *Client) GetConversation(ctx context.Context, params GetConversationParams) (*GetConversation200Response, error) {
	return sendJSON[*GetConversation200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/conversations",
		query: []param{
			{"id", params.Id},
		},
	})
}
