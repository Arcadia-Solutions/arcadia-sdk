package arcadia

import (
	"context"
	"net/http"
)

// CreateCSSSheet sends POST /api/css-sheets
func (c *Client) CreateCSSSheet(ctx context.Context, userCreatedCssSheet UserCreatedCssSheet) (*EditCSSSheet200Response, error) {
	return sendJSON[*EditCSSSheet200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/css-sheets",
		body:   userCreatedCssSheet,
	})
}

// EditCSSSheet sends PUT /api/css-sheets
func (c *Client) EditCSSSheet(ctx context.Context, editedCssSheet EditedCssSheet) (*EditCSSSheet200Response, error) {
	return sendJSON[*EditCSSSheet200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/css-sheets",
		body:   editedCssSheet,
	})
}

// GetCSSSheet sends GET /api/css-sheets/{name}
func (c *Client) GetCSSSheet(ctx context.Context, name string) (*EditCSSSheet200Response, error) {
	return sendJSON[*EditCSSSheet200Response](ctx, c, request{
		method:     http.MethodGet,
		path:       "/api/css-sheets/{name}",
		pathParams: []param{{"name", name}},
	})
}

// GetCSSSheetContent sends GET /api/css/{name}.css
func (c *Client) GetCSSSheetContent(ctx context.Context, name string) (*http.Response, error) {
	return c.send(ctx, request{
		method:     http.MethodGet,
		path:       "/api/css/{name}.css",
		pathParams: []param{{"name", name}},
	})
}

// GetCSSSheets sends GET /api/css-sheets
func (c *Client) GetCSSSheets(ctx context.Context) (*GetCSSSheets200Response, error) {
	return sendJSON[*GetCSSSheets200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/css-sheets",
	})
}
