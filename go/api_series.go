package arcadia

import (
	"context"
	"net/http"
)

// AddTitleGroupToSeries sends POST /api/series/title-group
func (c *Client) AddTitleGroupToSeries(ctx context.Context, addTitleGroupToSeriesRequest AddTitleGroupToSeriesRequest) (*AddTitleGroupToSeries200Response, error) {
	return sendJSON[*AddTitleGroupToSeries200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/series/title-group",
		body:   addTitleGroupToSeriesRequest,
	})
}

// CreateSeries sends POST /api/series
func (c *Client) CreateSeries(ctx context.Context, userCreatedSeries UserCreatedSeries) (*EditSeries200Response, error) {
	return sendJSON[*EditSeries200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/series",
		body:   userCreatedSeries,
	})
}

// DeleteSeriesParams holds the query parameters of DeleteSeries
type DeleteSeriesParams struct {
	Id int64
}

// DeleteSeries sends DELETE /api/series
func (c *Client) DeleteSeries(ctx context.Context, params DeleteSeriesParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/series",
		query: []param{
			{"id", params.Id},
		},
	})
}

// EditSeries sends PUT /api/series
func (c *Client) EditSeries(ctx context.Context, editedSeries EditedSeries) (*EditSeries200Response, error) {
	return sendJSON[*EditSeries200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/series",
		body:   editedSeries,
	})
}

// GetSeriesParams holds the query parameters of GetSeries
type GetSeriesParams struct {
	Id int64
}

// GetSeries sends GET /api/series
func (c *Client) GetSeries(ctx context.Context, params GetSeriesParams) (*GetSeries200Response, error) {
	return sendJSON[*GetSeries200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/series",
		query: []param{
			{"id", params.Id},
		},
	})
}

// RemoveTitleGroupFromSeries sends DELETE /api/series/title-group
func (c *Client) RemoveTitleGroupFromSeries(ctx context.Context, removeTitleGroupFromSeriesRequest RemoveTitleGroupFromSeriesRequest) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/series/title-group",
		body:   removeTitleGroupFromSeriesRequest,
	})
}
