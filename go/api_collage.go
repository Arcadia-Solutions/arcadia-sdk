package arcadia

import (
	"context"
	"net/http"
)

// CreateCollage sends POST /api/collages
func (c *Client) CreateCollage(ctx context.Context, userCreatedCollage UserCreatedCollage) (*EditCollage200Response, error) {
	return sendJSON[*EditCollage200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/collages",
		body:   userCreatedCollage,
	})
}

// DeleteCollageParams holds the query parameters of DeleteCollage
type DeleteCollageParams struct {
	CollageId int64
}

// DeleteCollage sends DELETE /api/collages
func (c *Client) DeleteCollage(ctx context.Context, params DeleteCollageParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/collages",
		query: []param{
			{"collage_id", params.CollageId},
		},
	})
}

// DeleteCollageEntryParams holds the query parameters of DeleteCollageEntry
type DeleteCollageEntryParams struct {
	CollageId    int64
	TitleGroupId int32
}

// DeleteCollageEntry sends DELETE /api/collages/entries
func (c *Client) DeleteCollageEntry(ctx context.Context, params DeleteCollageEntryParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/collages/entries",
		query: []param{
			{"collage_id", params.CollageId},
			{"title_group_id", params.TitleGroupId},
		},
	})
}

// EditCollage sends PUT /api/collages
func (c *Client) EditCollage(ctx context.Context, editedCollage EditedCollage) (*EditCollage200Response, error) {
	return sendJSON[*EditCollage200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/collages",
		body:   editedCollage,
	})
}

// GetCollageParams holds the query parameters of GetCollage
type GetCollageParams struct {
	Id int64
}

// GetCollage sends GET /api/collages
func (c *Client) GetCollage(ctx context.Context, params GetCollageParams) (*GetCollage200Response, error) {
	return sendJSON[*GetCollage200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/collages",
		query: []param{
			{"id", params.Id},
		},
	})
}

// InsertsEntriesIntoACollage Returns the collages the entries were added to
func (c *Client) InsertsEntriesIntoACollage(ctx context.Context, userCreatedCollageEntry []UserCreatedCollageEntry) (*InsertsEntriesIntoACollage201Response, error) {
	return sendJSON[*InsertsEntriesIntoACollage201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/collages/entries",
		body:   userCreatedCollageEntry,
	})
}
