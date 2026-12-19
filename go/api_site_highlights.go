package arcadia

import (
	"context"
	"net/http"
)

// CreateSiteHighlight sends POST /api/site-highlights
func (c *Client) CreateSiteHighlight(ctx context.Context, createSiteHighlight CreateSiteHighlight) (*CreateSiteHighlight200Response, error) {
	return sendJSON[*CreateSiteHighlight200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/site-highlights",
		body:   createSiteHighlight,
	})
}

// DeleteSiteHighlight sends DELETE /api/site-highlights/{id}
func (c *Client) DeleteSiteHighlight(ctx context.Context, id int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/site-highlights/{id}",
		pathParams: []param{{"id", id}},
	})
}

// EditSiteHighlight sends PUT /api/site-highlights/{id}
func (c *Client) EditSiteHighlight(ctx context.Context, id int32, editSiteHighlight EditSiteHighlight) (*CreateSiteHighlight200Response, error) {
	return sendJSON[*CreateSiteHighlight200Response](ctx, c, request{
		method:     http.MethodPut,
		path:       "/api/site-highlights/{id}",
		pathParams: []param{{"id", id}},
		body:       editSiteHighlight,
	})
}

// ListSiteHighlights sends GET /api/site-highlights
func (c *Client) ListSiteHighlights(ctx context.Context) (*ListSiteHighlights200Response, error) {
	return sendJSON[*ListSiteHighlights200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/site-highlights",
	})
}
