package arcadia

import (
	"context"
	"net/http"
)

// GetNotificationCounts sends GET /api/notifications/counts
func (c *Client) GetNotificationCounts(ctx context.Context) (*GetNotificationCounts200Response, error) {
	return sendJSON[*GetNotificationCounts200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/notifications/counts",
	})
}

// GetNotificationsParams holds the query parameters of GetNotifications
type GetNotificationsParams struct {
	IncludeRead bool
}

// GetNotifications sends GET /api/notifications
func (c *Client) GetNotifications(ctx context.Context, params GetNotificationsParams) (*GetNotifications200Response, error) {
	return sendJSON[*GetNotifications200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/notifications",
		query: []param{
			{"include_read", params.IncludeRead},
		},
	})
}

// MarkAllNotificationsAsRead sends POST /api/notifications/{kind}/read-all
func (c *Client) MarkAllNotificationsAsRead(ctx context.Context, kind NotificationKind) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPost,
		path:       "/api/notifications/{kind}/read-all",
		pathParams: []param{{"kind", kind}},
	})
}

// MarkHitAndRunNotificationAsRead sends POST /api/notifications/hit-and-runs/{torrent_id}/read
func (c *Client) MarkHitAndRunNotificationAsRead(ctx context.Context, torrentId int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPost,
		path:       "/api/notifications/hit-and-runs/{torrent_id}/read",
		pathParams: []param{{"torrent_id", torrentId}},
	})
}

// MarkReseedRequestNotificationsAsRead sends POST /api/notifications/reseed-requests/{torrent_id}/read
func (c *Client) MarkReseedRequestNotificationsAsRead(ctx context.Context, torrentId int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPost,
		path:       "/api/notifications/reseed-requests/{torrent_id}/read",
		pathParams: []param{{"torrent_id", torrentId}},
	})
}

// MarkTorrentDeletionNotificationsAsRead sends POST /api/notifications/torrent-deletions/read
func (c *Client) MarkTorrentDeletionNotificationsAsRead(ctx context.Context, markTorrentDeletionsAsReadForm MarkTorrentDeletionsAsReadForm) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/notifications/torrent-deletions/read",
		body:   markTorrentDeletionsAsReadForm,
	})
}
