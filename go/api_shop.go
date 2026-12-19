package arcadia

import (
	"context"
	"net/http"
)

// BuyFreeleechTokens sends POST /api/shop/buy-freeleech-tokens
func (c *Client) BuyFreeleechTokens(ctx context.Context, buyFreeleechTokensRequest BuyFreeleechTokensRequest) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/shop/buy-freeleech-tokens",
		body:   buyFreeleechTokensRequest,
	})
}

// BuyPromotion sends POST /api/shop/buy-promotion
func (c *Client) BuyPromotion(ctx context.Context) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/shop/buy-promotion",
	})
}

// BuyUpload sends POST /api/shop/buy-upload
func (c *Client) BuyUpload(ctx context.Context, buyUploadRequest BuyUploadRequest) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/shop/buy-upload",
		body:   buyUploadRequest,
	})
}

// GetShopPricing sends GET /api/shop/pricing
func (c *Client) GetShopPricing(ctx context.Context) (*GetShopPricing200Response, error) {
	return sendJSON[*GetShopPricing200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/shop/pricing",
	})
}
