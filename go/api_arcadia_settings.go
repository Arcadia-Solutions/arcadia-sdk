package arcadia

import (
	"context"
	"net/http"
)

// GetArcadiaSettings sends GET /api/arcadia-settings
func (c *Client) GetArcadiaSettings(ctx context.Context) (*GetArcadiaSettings200Response, error) {
	return sendJSON[*GetArcadiaSettings200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/arcadia-settings",
	})
}

// GetPublicArcadiaSettings sends GET /api/arcadia-settings/public
func (c *Client) GetPublicArcadiaSettings(ctx context.Context) (*GetPublicArcadiaSettings200Response, error) {
	return sendJSON[*GetPublicArcadiaSettings200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/arcadia-settings/public",
	})
}

// UpdateArcadiaSettings sends PUT /api/arcadia-settings
func (c *Client) UpdateArcadiaSettings(ctx context.Context, arcadiaSettings ArcadiaSettings) (*GetArcadiaSettings200Response, error) {
	return sendJSON[*GetArcadiaSettings200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/arcadia-settings",
		body:   arcadiaSettings,
	})
}
