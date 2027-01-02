package arcadia

import (
	"context"
	"net/http"
	"time"
)

// CheckMissingRegistrationIps Checks and stores the registration ips that were never checked
func (c *Client) CheckMissingRegistrationIps(ctx context.Context) (*CheckMissingRegistrationIps200Response, error) {
	return sendJSON[*CheckMissingRegistrationIps200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/maintenance-tools/check-missing-registration-ips",
	})
}

// DeleteEmptyTitleGroups Deletes the title groups without any undeleted torrent nor torrent request
func (c *Client) DeleteEmptyTitleGroups(ctx context.Context, deleteEmptyTitleGroupsRequest DeleteEmptyTitleGroupsRequest) (*DeleteEmptyTitleGroups200Response, error) {
	return sendJSON[*DeleteEmptyTitleGroups200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/maintenance-tools/delete-empty-title-groups",
		body:   deleteEmptyTitleGroupsRequest,
	})
}

// FetchMissingPublicRatings Creates the missing ratings of every title group's external links, they are fetched in the background
func (c *Client) FetchMissingPublicRatings(ctx context.Context) (*FetchMissingPublicRatings200Response, error) {
	return sendJSON[*FetchMissingPublicRatings200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/maintenance-tools/fetch-missing-public-ratings",
	})
}

// GetEmptyTitleGroupsParams holds the query parameters of GetEmptyTitleGroups
type GetEmptyTitleGroupsParams struct {
	CreatedAfter  *time.Time // Only title groups created at or after this date
	CreatedBefore *time.Time // Only title groups created strictly before this date
	CountOnly     *bool      // Only return the amount, `title_groups` is then empty
}

// GetEmptyTitleGroups The title groups without any undeleted torrent nor torrent request
func (c *Client) GetEmptyTitleGroups(ctx context.Context, params GetEmptyTitleGroupsParams) (*GetEmptyTitleGroups200Response, error) {
	return sendJSON[*GetEmptyTitleGroups200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/maintenance-tools/empty-title-groups",
		query: []param{
			{"created_after", params.CreatedAfter},
			{"created_before", params.CreatedBefore},
			{"count_only", params.CountOnly},
		},
	})
}

// RecomputeCachedAmounts sends POST /api/maintenance-tools/recompute-cached-amounts
func (c *Client) RecomputeCachedAmounts(ctx context.Context) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/maintenance-tools/recompute-cached-amounts",
	})
}

// RehashTorrentsWithSourceTag sends POST /api/maintenance-tools/rehash-torrents
func (c *Client) RehashTorrentsWithSourceTag(ctx context.Context) (*RehashTorrentsWithSourceTag200Response, error) {
	return sendJSON[*RehashTorrentsWithSourceTag200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/maintenance-tools/rehash-torrents",
	})
}
