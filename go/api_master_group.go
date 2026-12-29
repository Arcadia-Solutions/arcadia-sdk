package arcadia

import (
	"context"
	"net/http"
)

// CreateMasterGroup sends POST /api/master-groups
func (c *Client) CreateMasterGroup(ctx context.Context, userCreatedMasterGroup UserCreatedMasterGroup) (*CreateMasterGroup201Response, error) {
	return sendJSON[*CreateMasterGroup201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/master-groups",
		body:   userCreatedMasterGroup,
	})
}
