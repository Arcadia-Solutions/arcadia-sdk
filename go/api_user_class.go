package arcadia

import (
	"context"
	"net/http"
)

// CreateUserClass sends POST /api/user-classes
func (c *Client) CreateUserClass(ctx context.Context, userCreatedUserClass UserCreatedUserClass) (*CreateUserClass201Response, error) {
	return sendJSON[*CreateUserClass201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/user-classes",
		body:   userCreatedUserClass,
	})
}

// DeleteUserClass sends DELETE /api/user-classes/{name}
func (c *Client) DeleteUserClass(ctx context.Context, name string, deleteUserClass DeleteUserClass) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/user-classes/{name}",
		pathParams: []param{{"name", name}},
		body:       deleteUserClass,
	})
}

// EditUserClass sends PUT /api/user-classes/{name}
func (c *Client) EditUserClass(ctx context.Context, name string, editedUserClass EditedUserClass) (*CreateUserClass201Response, error) {
	return sendJSON[*CreateUserClass201Response](ctx, c, request{
		method:     http.MethodPut,
		path:       "/api/user-classes/{name}",
		pathParams: []param{{"name", name}},
		body:       editedUserClass,
	})
}

// GetAllUserClasses sends GET /api/user-classes
func (c *Client) GetAllUserClasses(ctx context.Context) (*GetAllUserClasses200Response, error) {
	return sendJSON[*GetAllUserClasses200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/user-classes",
	})
}
