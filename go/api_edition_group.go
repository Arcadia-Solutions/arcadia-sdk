package arcadia

import (
	"context"
	"net/http"
)

// CreateEditionGroup sends POST /api/edition-groups
func (c *Client) CreateEditionGroup(ctx context.Context, userCreatedEditionGroup UserCreatedEditionGroup) (*EditEditionGroup200Response, error) {
	return sendJSON[*EditEditionGroup200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/edition-groups",
		body:   userCreatedEditionGroup,
	})
}

// DeleteEditionGroupParams holds the query parameters of DeleteEditionGroup
type DeleteEditionGroupParams struct {
	EditionGroupId int32
}

// DeleteEditionGroup sends DELETE /api/edition-groups
func (c *Client) DeleteEditionGroup(ctx context.Context, params DeleteEditionGroupParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/edition-groups",
		query: []param{
			{"edition_group_id", params.EditionGroupId},
		},
	})
}

// EditEditionGroup sends PUT /api/edition-groups
func (c *Client) EditEditionGroup(ctx context.Context, editedEditionGroup EditedEditionGroup) (*EditEditionGroup200Response, error) {
	return sendJSON[*EditEditionGroup200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/edition-groups",
		body:   editedEditionGroup,
	})
}
