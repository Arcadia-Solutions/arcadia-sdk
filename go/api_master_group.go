package arcadia

import (
	"context"
	"net/http"
)

// EditMasterGroup sends PUT /api/master-groups
func (c *Client) EditMasterGroup(ctx context.Context, editedMasterGroup EditedMasterGroup) (*EditMasterGroup200Response, error) {
	return sendJSON[*EditMasterGroup200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/master-groups",
		body:   editedMasterGroup,
	})
}

// LinkTitleGroupsInMasterGroup sends POST /api/master-groups/title-group
func (c *Client) LinkTitleGroupsInMasterGroup(ctx context.Context, linkTitleGroupsInMasterGroupRequest LinkTitleGroupsInMasterGroupRequest) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/master-groups/title-group",
		body:   linkTitleGroupsInMasterGroupRequest,
	})
}

// RemoveTitleGroupFromMasterGroup sends DELETE /api/master-groups/title-group
func (c *Client) RemoveTitleGroupFromMasterGroup(ctx context.Context, removeTitleGroupFromMasterGroupRequest RemoveTitleGroupFromMasterGroupRequest) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/master-groups/title-group",
		body:   removeTitleGroupFromMasterGroupRequest,
	})
}
