package arcadia

import (
	"context"
	"net/http"
)

// GetForumStatsParams holds the query parameters of GetForumStats
type GetForumStatsParams struct {
	From     string
	To       string
	Interval StatsInterval
	GroupBy  ForumStatsGroupBy
	Metric   ForumStatsMetric
}

// GetForumStats sends GET /api/stats/forum
func (c *Client) GetForumStats(ctx context.Context, params GetForumStatsParams) (*GetForumStats200Response, error) {
	return sendJSON[*GetForumStats200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/stats/forum",
		query: []param{
			{"from", params.From},
			{"to", params.To},
			{"interval", params.Interval},
			{"group_by", params.GroupBy},
			{"metric", params.Metric},
		},
	})
}

// GetTorrentStatsParams holds the query parameters of GetTorrentStats
type GetTorrentStatsParams struct {
	From     string
	To       string
	Interval StatsInterval
	GroupBy  TorrentStatsGroupBy
}

// GetTorrentStats Only returns the deleted torrents and the title groups per release year when no grouping is selected
func (c *Client) GetTorrentStats(ctx context.Context, params GetTorrentStatsParams) (*GetTorrentStats200Response, error) {
	return sendJSON[*GetTorrentStats200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/stats/torrents",
		query: []param{
			{"from", params.From},
			{"to", params.To},
			{"interval", params.Interval},
			{"group_by", params.GroupBy},
		},
	})
}

// GetUserStatsParams holds the query parameters of GetUserStats
type GetUserStatsParams struct {
	From     string
	To       string
	Interval StatsInterval
}

// GetUserStats sends GET /api/stats/users
func (c *Client) GetUserStats(ctx context.Context, params GetUserStatsParams) (*GetUserStats200Response, error) {
	return sendJSON[*GetUserStats200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/stats/users",
		query: []param{
			{"from", params.From},
			{"to", params.To},
			{"interval", params.Interval},
		},
	})
}
