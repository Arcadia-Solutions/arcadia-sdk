package arcadia

import (
	"context"
	"net/http"
)

// CreateUserApplication sends POST /api/auth/apply
func (c *Client) CreateUserApplication(ctx context.Context, userCreatedUserApplication UserCreatedUserApplication) (*CreateUserApplication201Response, error) {
	return sendJSON[*CreateUserApplication201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/auth/apply",
		body:   userCreatedUserApplication,
	})
}

// GetUserApplicationsParams holds the query parameters of GetUserApplications
type GetUserApplicationsParams struct {
	PageSize *int64  // Maximum number of applications to return (default: 50)
	Page     *int64  // Page (default: 1)
	Status   *string // Filter by application status: 'pending', 'accepted', or 'rejected'
}

// GetUserApplications sends GET /api/user-applications
func (c *Client) GetUserApplications(ctx context.Context, params GetUserApplicationsParams) (*GetUserApplications200Response, error) {
	return sendJSON[*GetUserApplications200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/user-applications",
		query: []param{
			{"page_size", params.PageSize},
			{"page", params.Page},
			{"status", params.Status},
		},
	})
}

// UpdateUserApplicationStatus sends PUT /api/user-applications
func (c *Client) UpdateUserApplicationStatus(ctx context.Context, updateUserApplication UpdateUserApplication) (*CreateUserApplication201Response, error) {
	return sendJSON[*CreateUserApplication201Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/user-applications",
		body:   updateUserApplication,
	})
}
