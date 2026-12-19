package arcadia

import (
	"context"
	"net/http"
)

// CreateTorrentRequest sends POST /api/torrent-requests
func (c *Client) CreateTorrentRequest(ctx context.Context, userCreatedTorrentRequest UserCreatedTorrentRequest) (*CreateTorrentRequest200Response, error) {
	return sendJSON[*CreateTorrentRequest200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/torrent-requests",
		body:   userCreatedTorrentRequest,
	})
}

// CreateTorrentRequestComment sends POST /api/torrent-requests/comment
func (c *Client) CreateTorrentRequestComment(ctx context.Context, userCreatedTorrentRequestComment UserCreatedTorrentRequestComment) (*CreateTorrentRequestComment201Response, error) {
	return sendJSON[*CreateTorrentRequestComment201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/torrent-requests/comment",
		body:   userCreatedTorrentRequestComment,
	})
}

// CreateTorrentRequestVote sends POST /api/torrent-requests/vote
func (c *Client) CreateTorrentRequestVote(ctx context.Context, userCreatedTorrentRequestVote UserCreatedTorrentRequestVote) (*CreateTorrentRequestVote200Response, error) {
	return sendJSON[*CreateTorrentRequestVote200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/torrent-requests/vote",
		body:   userCreatedTorrentRequestVote,
	})
}

// DeleteTorrentRequest sends DELETE /api/torrent-requests
func (c *Client) DeleteTorrentRequest(ctx context.Context, torrentRequestToDelete TorrentRequestToDelete) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/torrent-requests",
		body:   torrentRequestToDelete,
	})
}

// DeleteTorrentRequestComment sends DELETE /api/torrent-requests/comment/{id}
func (c *Client) DeleteTorrentRequestComment(ctx context.Context, id int64) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/torrent-requests/comment/{id}",
		pathParams: []param{{"id", id}},
	})
}

// FillTorrentRequest sends POST /api/torrent-requests/fill
func (c *Client) FillTorrentRequest(ctx context.Context, torrentRequestFill TorrentRequestFill) (*FillTorrentRequest200Response, error) {
	return sendJSON[*FillTorrentRequest200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/torrent-requests/fill",
		body:   torrentRequestFill,
	})
}

// GetTorrentRequestParams holds the query parameters of GetTorrentRequest
type GetTorrentRequestParams struct {
	Id int64
}

// GetTorrentRequest sends GET /api/torrent-requests
func (c *Client) GetTorrentRequest(ctx context.Context, params GetTorrentRequestParams) (*GetTorrentRequest200Response, error) {
	return sendJSON[*GetTorrentRequest200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/torrent-requests",
		query: []param{
			{"id", params.Id},
		},
	})
}

// UnfillTorrentRequest sends POST /api/torrent-requests/unfill
func (c *Client) UnfillTorrentRequest(ctx context.Context, torrentRequestUnfill TorrentRequestUnfill) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/torrent-requests/unfill",
		body:   torrentRequestUnfill,
	})
}
