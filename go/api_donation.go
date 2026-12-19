package arcadia

import (
	"context"
	"net/http"
)

// CreateDonation sends POST /api/donations
func (c *Client) CreateDonation(ctx context.Context, userCreatedDonation UserCreatedDonation) (*EditDonation200Response, error) {
	return sendJSON[*EditDonation200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/donations",
		body:   userCreatedDonation,
	})
}

// DeleteDonation sends DELETE /api/donations
func (c *Client) DeleteDonation(ctx context.Context, deletedDonation DeletedDonation) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/donations",
		body:   deletedDonation,
	})
}

// EditDonation sends PUT /api/donations
func (c *Client) EditDonation(ctx context.Context, editedDonation EditedDonation) (*EditDonation200Response, error) {
	return sendJSON[*EditDonation200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/donations",
		body:   editedDonation,
	})
}

// SearchDonationsParams holds the query parameters of SearchDonations
type SearchDonationsParams struct {
	DonatedById      *int32
	CreatedById      *int32
	MinAmount        *float64
	MaxAmount        *float64
	DonatedAtStart   *string
	DonatedAtEnd     *string
	OrderByColumn    *DonationOrderBy
	OrderByDirection *OrderByDirection
	Page             int32
	PageSize         int32
}

// SearchDonations sends GET /api/donations
func (c *Client) SearchDonations(ctx context.Context, params SearchDonationsParams) (*SearchDonations200Response, error) {
	return sendJSON[*SearchDonations200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/donations",
		query: []param{
			{"donated_by_id", params.DonatedById},
			{"created_by_id", params.CreatedById},
			{"min_amount", params.MinAmount},
			{"max_amount", params.MaxAmount},
			{"donated_at_start", params.DonatedAtStart},
			{"donated_at_end", params.DonatedAtEnd},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}
