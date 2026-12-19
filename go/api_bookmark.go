package arcadia

import (
	"context"
	"net/http"
)

// CreateTitleGroupBookmark sends POST /api/title-group-bookmarks
func (c *Client) CreateTitleGroupBookmark(ctx context.Context, userCreatedTitleGroupBookmark UserCreatedTitleGroupBookmark) (*GetTitleGroupBookmark200Response, error) {
	return sendJSON[*GetTitleGroupBookmark200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/title-group-bookmarks",
		body:   userCreatedTitleGroupBookmark,
	})
}

// EditTitleGroupBookmark sends PUT /api/title-group-bookmarks
func (c *Client) EditTitleGroupBookmark(ctx context.Context, editedTitleGroupBookmark EditedTitleGroupBookmark) (*GetTitleGroupBookmark200Response, error) {
	return sendJSON[*GetTitleGroupBookmark200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/title-group-bookmarks",
		body:   editedTitleGroupBookmark,
	})
}

// GetTitleGroupBookmarkParams holds the query parameters of GetTitleGroupBookmark
type GetTitleGroupBookmarkParams struct {
	Id int64
}

// GetTitleGroupBookmark sends GET /api/title-group-bookmarks
func (c *Client) GetTitleGroupBookmark(ctx context.Context, params GetTitleGroupBookmarkParams) (*GetTitleGroupBookmark200Response, error) {
	return sendJSON[*GetTitleGroupBookmark200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/title-group-bookmarks",
		query: []param{
			{"id", params.Id},
		},
	})
}

// RemoveTitleGroupBookmarkParams holds the query parameters of RemoveTitleGroupBookmark
type RemoveTitleGroupBookmarkParams struct {
	Id int64
}

// RemoveTitleGroupBookmark sends DELETE /api/title-group-bookmarks
func (c *Client) RemoveTitleGroupBookmark(ctx context.Context, params RemoveTitleGroupBookmarkParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/title-group-bookmarks",
		query: []param{
			{"id", params.Id},
		},
	})
}
