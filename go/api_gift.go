package arcadia

import (
	"context"
	"net/http"
)

// CreateGift sends POST /api/gifts
func (c *Client) CreateGift(ctx context.Context, userCreatedGift UserCreatedGift) (*CreateGift200Response, error) {
	return sendJSON[*CreateGift200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/gifts",
		body:   userCreatedGift,
	})
}

// CreateMassGift sends POST /api/gifts/mass
func (c *Client) CreateMassGift(ctx context.Context, massGiftRequest MassGiftRequest) (*CreateMassGift201Response, error) {
	return sendJSON[*CreateMassGift201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/gifts/mass",
		body:   massGiftRequest,
	})
}
