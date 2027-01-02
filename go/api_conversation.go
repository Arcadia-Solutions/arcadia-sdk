package arcadia

import (
	"context"
	"net/http"
)

// CreateConversation Creates the conversation with its first message
func (c *Client) CreateConversation(ctx context.Context, userCreatedConversation UserCreatedConversation) (*CreateConversation201Response, error) {
	return sendJSON[*CreateConversation201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/conversations",
		body:   userCreatedConversation,
	})
}

// CreateConversationMessage sends POST /api/conversations/messages
func (c *Client) CreateConversationMessage(ctx context.Context, userCreatedConversationMessage UserCreatedConversationMessage) (*CreateConversationMessage201Response, error) {
	return sendJSON[*CreateConversationMessage201Response](ctx, c, request{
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

// DeleteConversations sends DELETE /api/conversations
func (c *Client) DeleteConversations(ctx context.Context, deleteConversationsForm DeleteConversationsForm) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/conversations",
		body:   deleteConversationsForm,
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

// UpdateConversationsReadStatus sends PUT /api/conversations/read-status
func (c *Client) UpdateConversationsReadStatus(ctx context.Context, updateConversationsReadStatusForm UpdateConversationsReadStatusForm) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/conversations/read-status",
		body:   updateConversationsReadStatusForm,
	})
}
