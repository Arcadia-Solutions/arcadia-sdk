package arcadia

import (
	"context"
	"net/http"
)

// GetHomeData sends GET /api/home
func (c *Client) GetHomeData(ctx context.Context) (*GetHomeData200Response, error) {
	return sendJSON[*GetHomeData200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/home",
	})
}
