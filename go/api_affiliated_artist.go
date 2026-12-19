package arcadia

import (
	"context"
	"net/http"
)

// CreateArtistAffiliation sends POST /api/affiliated-artists
func (c *Client) CreateArtistAffiliation(ctx context.Context, userCreatedAffiliatedArtist []UserCreatedAffiliatedArtist) (*CreateArtistAffiliation200Response, error) {
	return sendJSON[*CreateArtistAffiliation200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/affiliated-artists",
		body:   userCreatedAffiliatedArtist,
	})
}

// DeleteArtistAffiliation sends DELETE /api/affiliated-artists
func (c *Client) DeleteArtistAffiliation(ctx context.Context, removeAffiliatedArtistsForm RemoveAffiliatedArtistsForm) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/affiliated-artists",
		body:   removeAffiliatedArtistsForm,
	})
}
