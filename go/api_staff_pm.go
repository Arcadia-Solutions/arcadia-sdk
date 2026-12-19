package arcadia

import (
	"context"
	"net/http"
)

// CreateStaffPM sends POST /api/staff-pms
func (c *Client) CreateStaffPM(ctx context.Context, userCreatedStaffPm UserCreatedStaffPm) (*CreateStaffPM201Response, error) {
	return sendJSON[*CreateStaffPM201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/staff-pms",
		body:   userCreatedStaffPm,
	})
}

// CreateStaffPMMessage sends POST /api/staff-pms/messages
func (c *Client) CreateStaffPMMessage(ctx context.Context, userCreatedStaffPmMessage UserCreatedStaffPmMessage) (*CreateStaffPMMessage201Response, error) {
	return sendJSON[*CreateStaffPMMessage201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/staff-pms/messages",
		body:   userCreatedStaffPmMessage,
	})
}

// GetStaffPM sends GET /api/staff-pms/{id}
func (c *Client) GetStaffPM(ctx context.Context, id int64) (*GetStaffPM200Response, error) {
	return sendJSON[*GetStaffPM200Response](ctx, c, request{
		method:     http.MethodGet,
		path:       "/api/staff-pms/{id}",
		pathParams: []param{{"id", id}},
	})
}

// ListStaffPMs sends GET /api/staff-pms
func (c *Client) ListStaffPMs(ctx context.Context) (*ListStaffPMs200Response, error) {
	return sendJSON[*ListStaffPMs200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/staff-pms",
	})
}

// ResolveStaffPM sends PUT /api/staff-pms/{id}/resolve
func (c *Client) ResolveStaffPM(ctx context.Context, id int64) (*CreateStaffPM201Response, error) {
	return sendJSON[*CreateStaffPM201Response](ctx, c, request{
		method:     http.MethodPut,
		path:       "/api/staff-pms/{id}/resolve",
		pathParams: []param{{"id", id}},
	})
}

// UnresolveStaffPM sends PUT /api/staff-pms/{id}/unresolve
func (c *Client) UnresolveStaffPM(ctx context.Context, id int64) (*CreateStaffPM201Response, error) {
	return sendJSON[*CreateStaffPM201Response](ctx, c, request{
		method:     http.MethodPut,
		path:       "/api/staff-pms/{id}/unresolve",
		pathParams: []param{{"id", id}},
	})
}
