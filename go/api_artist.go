package arcadia

import (
	"context"
	"net/http"
)

// CreateArtists sends POST /api/artists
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
