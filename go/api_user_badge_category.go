package arcadia

import (
	"context"
	"net/http"
)

// CreateUserBadgeCategory sends POST /api/user-badge-categories
func (c *Client) CreateUserBadgeCategory(ctx context.Context, userCreatedUserBadgeCategory UserCreatedUserBadgeCategory) (*EditUserBadgeCategory200Response, error) {
	return sendJSON[*EditUserBadgeCategory200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/user-badge-categories",
		body:   userCreatedUserBadgeCategory,
	})
}

// DeleteUserBadgeCategory sends DELETE /api/user-badge-categories/{id}
func (c *Client) DeleteUserBadgeCategory(ctx context.Context, id int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/user-badge-categories/{id}",
		pathParams: []param{{"id", id}},
	})
}

// EditUserBadgeCategory sends PUT /api/user-badge-categories
func (c *Client) EditUserBadgeCategory(ctx context.Context, editedUserBadgeCategory EditedUserBadgeCategory) (*EditUserBadgeCategory200Response, error) {
	return sendJSON[*EditUserBadgeCategory200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/user-badge-categories",
		body:   editedUserBadgeCategory,
	})
}

// ListUserBadgeCategories sends GET /api/user-badge-categories
func (c *Client) ListUserBadgeCategories(ctx context.Context) (*ListUserBadgeCategories200Response, error) {
	return sendJSON[*ListUserBadgeCategories200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/user-badge-categories",
	})
}
