package arcadia

import (
	"context"
	"net/http"
)

// CreateArtistTitleGroupsSubscriptionParams holds the query parameters of CreateArtistTitleGroupsSubscription
type CreateArtistTitleGroupsSubscriptionParams struct {
	ArtistId int64
}

// CreateArtistTitleGroupsSubscription sends POST /api/subscriptions/artist-title-groups
func (c *Client) CreateArtistTitleGroupsSubscription(ctx context.Context, params CreateArtistTitleGroupsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/subscriptions/artist-title-groups",
		query: []param{
			{"artist_id", params.ArtistId},
		},
	})
}

// CreateCollageSubscriptionParams holds the query parameters of CreateCollageSubscription
type CreateCollageSubscriptionParams struct {
	CollageId int64
}

// CreateCollageSubscription sends POST /api/subscriptions/collages
func (c *Client) CreateCollageSubscription(ctx context.Context, params CreateCollageSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/subscriptions/collages",
		query: []param{
			{"collage_id", params.CollageId},
		},
	})
}

// CreateForumSubCategoryThreadsSubscriptionParams holds the query parameters of CreateForumSubCategoryThreadsSubscription
type CreateForumSubCategoryThreadsSubscriptionParams struct {
	ForumSubCategoryId int32
}

// CreateForumSubCategoryThreadsSubscription sends POST /api/subscriptions/forum-sub-category-threads
func (c *Client) CreateForumSubCategoryThreadsSubscription(ctx context.Context, params CreateForumSubCategoryThreadsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/subscriptions/forum-sub-category-threads",
		query: []param{
			{"forum_sub_category_id", params.ForumSubCategoryId},
		},
	})
}

// CreateForumThreadPostsSubscriptionParams holds the query parameters of CreateForumThreadPostsSubscription
type CreateForumThreadPostsSubscriptionParams struct {
	ThreadId int64
}

// CreateForumThreadPostsSubscription sends POST /api/subscriptions/forum-thread-posts
func (c *Client) CreateForumThreadPostsSubscription(ctx context.Context, params CreateForumThreadPostsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/subscriptions/forum-thread-posts",
		query: []param{
			{"thread_id", params.ThreadId},
		},
	})
}

// CreateTitleGroupCommentsSubscriptionParams holds the query parameters of CreateTitleGroupCommentsSubscription
type CreateTitleGroupCommentsSubscriptionParams struct {
	TitleGroupId int32
}

// CreateTitleGroupCommentsSubscription sends POST /api/subscriptions/title-group-comments
func (c *Client) CreateTitleGroupCommentsSubscription(ctx context.Context, params CreateTitleGroupCommentsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/subscriptions/title-group-comments",
		query: []param{
			{"title_group_id", params.TitleGroupId},
		},
	})
}

// CreateTitleGroupTorrentsSubscriptionParams holds the query parameters of CreateTitleGroupTorrentsSubscription
type CreateTitleGroupTorrentsSubscriptionParams struct {
	TitleGroupId int32
}

// CreateTitleGroupTorrentsSubscription sends POST /api/subscriptions/title-group-torrents
func (c *Client) CreateTitleGroupTorrentsSubscription(ctx context.Context, params CreateTitleGroupTorrentsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/subscriptions/title-group-torrents",
		query: []param{
			{"title_group_id", params.TitleGroupId},
		},
	})
}

// CreateTorrentRequestCommentsSubscriptionParams holds the query parameters of CreateTorrentRequestCommentsSubscription
type CreateTorrentRequestCommentsSubscriptionParams struct {
	TorrentRequestId int64
}

// CreateTorrentRequestCommentsSubscription sends POST /api/subscriptions/torrent-request-comments
func (c *Client) CreateTorrentRequestCommentsSubscription(ctx context.Context, params CreateTorrentRequestCommentsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/subscriptions/torrent-request-comments",
		query: []param{
			{"torrent_request_id", params.TorrentRequestId},
		},
	})
}

// GetArtistTitleGroupsSubscriptionsParams holds the query parameters of GetArtistTitleGroupsSubscriptions
type GetArtistTitleGroupsSubscriptionsParams struct {
	Page             int32
	PageSize         int32
	OrderByColumn    SubscriptionOrderByColumn
	OrderByDirection OrderByDirection
}

// GetArtistTitleGroupsSubscriptions sends GET /api/subscriptions/artist-title-groups
func (c *Client) GetArtistTitleGroupsSubscriptions(ctx context.Context, params GetArtistTitleGroupsSubscriptionsParams) (*GetArtistTitleGroupsSubscriptions200Response, error) {
	return sendJSON[*GetArtistTitleGroupsSubscriptions200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/subscriptions/artist-title-groups",
		query: []param{
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// GetCollageSubscriptionsParams holds the query parameters of GetCollageSubscriptions
type GetCollageSubscriptionsParams struct {
	Page             int32
	PageSize         int32
	OrderByColumn    SubscriptionOrderByColumn
	OrderByDirection OrderByDirection
}

// GetCollageSubscriptions sends GET /api/subscriptions/collages
func (c *Client) GetCollageSubscriptions(ctx context.Context, params GetCollageSubscriptionsParams) (*GetCollageSubscriptions200Response, error) {
	return sendJSON[*GetCollageSubscriptions200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/subscriptions/collages",
		query: []param{
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// GetForumSubCategoryThreadsSubscriptionsParams holds the query parameters of GetForumSubCategoryThreadsSubscriptions
type GetForumSubCategoryThreadsSubscriptionsParams struct {
	Page             int32
	PageSize         int32
	OrderByColumn    SubscriptionOrderByColumn
	OrderByDirection OrderByDirection
}

// GetForumSubCategoryThreadsSubscriptions sends GET /api/subscriptions/forum-sub-category-threads
func (c *Client) GetForumSubCategoryThreadsSubscriptions(ctx context.Context, params GetForumSubCategoryThreadsSubscriptionsParams) (*GetForumSubCategoryThreadsSubscriptions200Response, error) {
	return sendJSON[*GetForumSubCategoryThreadsSubscriptions200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/subscriptions/forum-sub-category-threads",
		query: []param{
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// GetForumThreadPostsSubscriptionsParams holds the query parameters of GetForumThreadPostsSubscriptions
type GetForumThreadPostsSubscriptionsParams struct {
	Page             int32
	PageSize         int32
	OrderByColumn    SubscriptionOrderByColumn
	OrderByDirection OrderByDirection
}

// GetForumThreadPostsSubscriptions sends GET /api/subscriptions/forum-thread-posts
func (c *Client) GetForumThreadPostsSubscriptions(ctx context.Context, params GetForumThreadPostsSubscriptionsParams) (*GetForumThreadPostsSubscriptions200Response, error) {
	return sendJSON[*GetForumThreadPostsSubscriptions200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/subscriptions/forum-thread-posts",
		query: []param{
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// GetTitleGroupCommentsSubscriptionsParams holds the query parameters of GetTitleGroupCommentsSubscriptions
type GetTitleGroupCommentsSubscriptionsParams struct {
	Page             int32
	PageSize         int32
	OrderByColumn    SubscriptionOrderByColumn
	OrderByDirection OrderByDirection
}

// GetTitleGroupCommentsSubscriptions sends GET /api/subscriptions/title-group-comments
func (c *Client) GetTitleGroupCommentsSubscriptions(ctx context.Context, params GetTitleGroupCommentsSubscriptionsParams) (*GetTitleGroupCommentsSubscriptions200Response, error) {
	return sendJSON[*GetTitleGroupCommentsSubscriptions200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/subscriptions/title-group-comments",
		query: []param{
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// GetTitleGroupTorrentsSubscriptionsParams holds the query parameters of GetTitleGroupTorrentsSubscriptions
type GetTitleGroupTorrentsSubscriptionsParams struct {
	Page             int32
	PageSize         int32
	OrderByColumn    SubscriptionOrderByColumn
	OrderByDirection OrderByDirection
}

// GetTitleGroupTorrentsSubscriptions sends GET /api/subscriptions/title-group-torrents
func (c *Client) GetTitleGroupTorrentsSubscriptions(ctx context.Context, params GetTitleGroupTorrentsSubscriptionsParams) (*GetTitleGroupCommentsSubscriptions200Response, error) {
	return sendJSON[*GetTitleGroupCommentsSubscriptions200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/subscriptions/title-group-torrents",
		query: []param{
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// GetTorrentRequestCommentsSubscriptionsParams holds the query parameters of GetTorrentRequestCommentsSubscriptions
type GetTorrentRequestCommentsSubscriptionsParams struct {
	Page             int32
	PageSize         int32
	OrderByColumn    SubscriptionOrderByColumn
	OrderByDirection OrderByDirection
}

// GetTorrentRequestCommentsSubscriptions sends GET /api/subscriptions/torrent-request-comments
func (c *Client) GetTorrentRequestCommentsSubscriptions(ctx context.Context, params GetTorrentRequestCommentsSubscriptionsParams) (*SearchTorrentRequests200Response, error) {
	return sendJSON[*SearchTorrentRequests200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/subscriptions/torrent-request-comments",
		query: []param{
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// RemoveArtistTitleGroupsSubscriptionParams holds the query parameters of RemoveArtistTitleGroupsSubscription
type RemoveArtistTitleGroupsSubscriptionParams struct {
	ArtistId int64
}

// RemoveArtistTitleGroupsSubscription sends DELETE /api/subscriptions/artist-title-groups
func (c *Client) RemoveArtistTitleGroupsSubscription(ctx context.Context, params RemoveArtistTitleGroupsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/subscriptions/artist-title-groups",
		query: []param{
			{"artist_id", params.ArtistId},
		},
	})
}

// RemoveCollageSubscriptionParams holds the query parameters of RemoveCollageSubscription
type RemoveCollageSubscriptionParams struct {
	CollageId int64
}

// RemoveCollageSubscription sends DELETE /api/subscriptions/collages
func (c *Client) RemoveCollageSubscription(ctx context.Context, params RemoveCollageSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/subscriptions/collages",
		query: []param{
			{"collage_id", params.CollageId},
		},
	})
}

// RemoveForumSubCategoryThreadsSubscriptionParams holds the query parameters of RemoveForumSubCategoryThreadsSubscription
type RemoveForumSubCategoryThreadsSubscriptionParams struct {
	ForumSubCategoryId int32
}

// RemoveForumSubCategoryThreadsSubscription sends DELETE /api/subscriptions/forum-sub-category-threads
func (c *Client) RemoveForumSubCategoryThreadsSubscription(ctx context.Context, params RemoveForumSubCategoryThreadsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/subscriptions/forum-sub-category-threads",
		query: []param{
			{"forum_sub_category_id", params.ForumSubCategoryId},
		},
	})
}

// RemoveForumThreadPostsSubscriptionParams holds the query parameters of RemoveForumThreadPostsSubscription
type RemoveForumThreadPostsSubscriptionParams struct {
	ThreadId int64
}

// RemoveForumThreadPostsSubscription sends DELETE /api/subscriptions/forum-thread-posts
func (c *Client) RemoveForumThreadPostsSubscription(ctx context.Context, params RemoveForumThreadPostsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/subscriptions/forum-thread-posts",
		query: []param{
			{"thread_id", params.ThreadId},
		},
	})
}

// RemoveTitleGroupCommentsSubscriptionParams holds the query parameters of RemoveTitleGroupCommentsSubscription
type RemoveTitleGroupCommentsSubscriptionParams struct {
	TitleGroupId int32
}

// RemoveTitleGroupCommentsSubscription sends DELETE /api/subscriptions/title-group-comments
func (c *Client) RemoveTitleGroupCommentsSubscription(ctx context.Context, params RemoveTitleGroupCommentsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/subscriptions/title-group-comments",
		query: []param{
			{"title_group_id", params.TitleGroupId},
		},
	})
}

// RemoveTitleGroupTorrentsSubscriptionParams holds the query parameters of RemoveTitleGroupTorrentsSubscription
type RemoveTitleGroupTorrentsSubscriptionParams struct {
	TitleGroupId int32
}

// RemoveTitleGroupTorrentsSubscription sends DELETE /api/subscriptions/title-group-torrents
func (c *Client) RemoveTitleGroupTorrentsSubscription(ctx context.Context, params RemoveTitleGroupTorrentsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/subscriptions/title-group-torrents",
		query: []param{
			{"title_group_id", params.TitleGroupId},
		},
	})
}

// RemoveTorrentRequestCommentsSubscriptionParams holds the query parameters of RemoveTorrentRequestCommentsSubscription
type RemoveTorrentRequestCommentsSubscriptionParams struct {
	TorrentRequestId int64
}

// RemoveTorrentRequestCommentsSubscription sends DELETE /api/subscriptions/torrent-request-comments
func (c *Client) RemoveTorrentRequestCommentsSubscription(ctx context.Context, params RemoveTorrentRequestCommentsSubscriptionParams) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/subscriptions/torrent-request-comments",
		query: []param{
			{"torrent_request_id", params.TorrentRequestId},
		},
	})
}
