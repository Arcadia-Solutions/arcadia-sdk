package arcadia

import (
	"context"
	"net/http"
)

// OAuthAuthorize sends POST /api/auth/oauth-authorize
func (c *Client) OAuthAuthorize(ctx context.Context, oAuthAuthorize OAuthAuthorize) (*OAuthAuthorize200Response, error) {
	return sendJSON[*OAuthAuthorize200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/auth/oauth-authorize",
		body:   oAuthAuthorize,
	})
}
