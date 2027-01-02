package arcadia

import (
	"context"
	"net/http"
)

// CreateArtists Returns the artists in the same order as the ones sent. An artist that already exists is returned as it is, which can be seen with its `created_at` attribute.
func (c *Client) CreateArtists(ctx context.Context, userCreatedArtist []UserCreatedArtist) (*CreateArtists201Response, error) {
	return sendJSON[*CreateArtists201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/artists",
		body:   userCreatedArtist,
	})
}

// DeleteArtistParams holds the query parameters of DeleteArtist
type DeleteArtistParams struct {
	ArtistId int64
}

// DeleteArtist sends DELETE /api/artists
func (c *Client) DeleteArtist(ctx context.Context, params DeleteArtistParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/artists",
		query: []param{
			{"artist_id", params.ArtistId},
		},
	})
}

// EditArtist sends PUT /api/artists
func (c *Client) EditArtist(ctx context.Context, editedArtist EditedArtist) (*EditArtist200Response, error) {
	return sendJSON[*EditArtist200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/artists",
		body:   editedArtist,
	})
}

// GetArtistParams holds the query parameters of GetArtist
type GetArtistParams struct {
	Id int64
}

// GetArtist sends GET /api/artists
func (c *Client) GetArtist(ctx context.Context, params GetArtistParams) (*GetArtist200Response, error) {
	return sendJSON[*GetArtist200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/artists",
		query: []param{
			{"id", params.Id},
		},
	})
}

// GetTopArtistsParams holds the query parameters of GetTopArtists
type GetTopArtistsParams struct {
	Period       TopPeriod
	Tags         []string // the tags of the title groups whose snatches are counted. Absent when they are not filtered by tags, as an empty list can't be written in a url
	TagMatchMode TagMatchMode
}

// GetTopArtists The artists whose title groups were snatched the most in the period, cached when they are not filtered by tags
func (c *Client) GetTopArtists(ctx context.Context, params GetTopArtistsParams) (*GetTopArtists200Response, error) {
	return sendJSON[*GetTopArtists200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/artists/top",
		query: []param{
			{"period", params.Period},
			{"tags[]", params.Tags},
			{"tag_match_mode", params.TagMatchMode},
		},
	})
}

// GetTopArtistsOfCustomPeriodParams holds the query parameters of GetTopArtistsOfCustomPeriod
type GetTopArtistsOfCustomPeriodParams struct {
	From         string   // in UTC
	To           string   // in UTC, this day is part of the period
	Tags         []string // the tags of the title groups whose snatches are counted. Absent when they are not filtered by tags, as an empty list can't be written in a url
	TagMatchMode TagMatchMode
}

// GetTopArtistsOfCustomPeriod The artists whose title groups were snatched the most between the two dates
func (c *Client) GetTopArtistsOfCustomPeriod(ctx context.Context, params GetTopArtistsOfCustomPeriodParams) (*GetTopArtists200Response, error) {
	return sendJSON[*GetTopArtists200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/artists/top/custom-period",
		query: []param{
			{"from", params.From},
			{"to", params.To},
			{"tags[]", params.Tags},
			{"tag_match_mode", params.TagMatchMode},
		},
	})
}
