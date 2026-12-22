package arcadia

import (
	"context"
	"net/http"
)

// SearchArtistsParams holds the query parameters of SearchArtists
type SearchArtistsParams struct {
	Name             *string
	Page             int32
	PageSize         int32
	OrderByColumn    ArtistSearchOrderByColumn
	OrderByDirection OrderByDirection
}

// SearchArtists sends GET /api/search/artists
func (c *Client) SearchArtists(ctx context.Context, params SearchArtistsParams) (*SearchArtists200Response, error) {
	return sendJSON[*SearchArtists200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/artists",
		query: []param{
			{"name", params.Name},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// SearchArtistsLiteParams holds the query parameters of SearchArtistsLite
type SearchArtistsLiteParams struct {
	Name string
}

// SearchArtistsLite sends GET /api/search/artists/lite
func (c *Client) SearchArtistsLite(ctx context.Context, params SearchArtistsLiteParams) (*SearchArtistsLite200Response, error) {
	return sendJSON[*SearchArtistsLite200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/artists/lite",
		query: []param{
			{"name", params.Name},
		},
	})
}

// SearchCollagesParams holds the query parameters of SearchCollages
type SearchCollagesParams struct {
	Name             *string
	Tags             []string
	Page             int32
	PageSize         int32
	OrderByColumn    CollageSearchOrderByColumn
	OrderByDirection OrderByDirection
}

// SearchCollages sends GET /api/search/collages
func (c *Client) SearchCollages(ctx context.Context, params SearchCollagesParams) (*SearchCollages200Response, error) {
	return sendJSON[*SearchCollages200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/collages",
		query: []param{
			{"name", params.Name},
			{"tags[]", params.Tags},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// SearchCollagesLiteParams holds the query parameters of SearchCollagesLite
type SearchCollagesLiteParams struct {
	Name          string
	ResultsAmount int32
}

// SearchCollagesLite sends GET /api/search/collages/lite
func (c *Client) SearchCollagesLite(ctx context.Context, params SearchCollagesLiteParams) (*SearchCollagesLite200Response, error) {
	return sendJSON[*SearchCollagesLite200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/collages/lite",
		query: []param{
			{"name", params.Name},
			{"results_amount", params.ResultsAmount},
		},
	})
}

// SearchConversationsParams holds the query parameters of SearchConversations
type SearchConversationsParams struct {
	SearchTerm       *string
	SearchTitlesOnly bool
	Page             int32
	PageSize         int32
	UserId           *int32
	OrderByColumn    ConversationSearchOrderByColumn
	OrderByDirection OrderByDirection
	AllConversations bool
}

// SearchConversations sends GET /api/search/conversations
func (c *Client) SearchConversations(ctx context.Context, params SearchConversationsParams) (*SearchConversations200Response, error) {
	return sendJSON[*SearchConversations200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/conversations",
		query: []param{
			{"search_term", params.SearchTerm},
			{"search_titles_only", params.SearchTitlesOnly},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"user_id", params.UserId},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"all_conversations", params.AllConversations},
		},
	})
}

// SearchForumParams holds the query parameters of SearchForum
type SearchForumParams struct {
	ThreadName *string
	Page       int32
	PageSize   int32
}

// SearchForum sends GET /api/search/forum
func (c *Client) SearchForum(ctx context.Context, params SearchForumParams) (*SearchForum200Response, error) {
	return sendJSON[*SearchForum200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/forum",
		query: []param{
			{"thread_name", params.ThreadName},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchForumPostsParams holds the query parameters of SearchForumPosts
type SearchForumPostsParams struct {
	CreatedById int32
	Page        int32
	PageSize    int32
}

// SearchForumPosts sends GET /api/search/forum/posts
func (c *Client) SearchForumPosts(ctx context.Context, params SearchForumPostsParams) (*SearchForumPosts200Response, error) {
	return sendJSON[*SearchForumPosts200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/forum/posts",
		query: []param{
			{"created_by_id", params.CreatedById},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchSeriesParams holds the query parameters of SearchSeries
type SearchSeriesParams struct {
	Name             *string
	Tags             []string
	OrderByColumn    SeriesSearchOrderByColumn
	OrderByDirection OrderByDirection
	Page             int32
	PageSize         int32
}

// SearchSeries sends GET /api/search/series
func (c *Client) SearchSeries(ctx context.Context, params SearchSeriesParams) (*SearchSeries200Response, error) {
	return sendJSON[*SearchSeries200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/series",
		query: []param{
			{"name", params.Name},
			{"tags[]", params.Tags},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchSeriesLiteParams holds the query parameters of SearchSeriesLite
type SearchSeriesLiteParams struct {
	Name string
}

// SearchSeriesLite sends GET /api/search/series/lite
func (c *Client) SearchSeriesLite(ctx context.Context, params SearchSeriesLiteParams) (*SearchSeriesLite200Response, error) {
	return sendJSON[*SearchSeriesLite200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/series/lite",
		query: []param{
			{"name", params.Name},
		},
	})
}

// SearchTitleGroupCommentsParams holds the query parameters of SearchTitleGroupComments
type SearchTitleGroupCommentsParams struct {
	Content  *string
	Page     int32
	PageSize int32
}

// SearchTitleGroupComments sends GET /api/search/title-group-comments
func (c *Client) SearchTitleGroupComments(ctx context.Context, params SearchTitleGroupCommentsParams) (*SearchTitleGroupComments200Response, error) {
	return sendJSON[*SearchTitleGroupComments200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/title-group-comments",
		query: []param{
			{"content", params.Content},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchTitleGroupInfoParams holds the query parameters of SearchTitleGroupInfo
type SearchTitleGroupInfoParams struct {
	Name        string
	ContentType *ContentType
}

// SearchTitleGroupInfo sends GET /api/search/title-groups/lite
func (c *Client) SearchTitleGroupInfo(ctx context.Context, params SearchTitleGroupInfoParams) (*SearchTitleGroupInfo200Response, error) {
	return sendJSON[*SearchTitleGroupInfo200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/title-groups/lite",
		query: []param{
			{"name", params.Name},
			{"content_type", params.ContentType},
		},
	})
}

// SearchTitleGroupRatingsParams holds the query parameters of SearchTitleGroupRatings
type SearchTitleGroupRatingsParams struct {
	TitleGroupId     int32
	MinimumRating    int32
	MaximumRating    int32
	Content          string
	OrderByColumn    TitleGroupRatingSearchOrderByColumn
	OrderByDirection OrderByDirection
	Page             int32
	PageSize         int32
}

// SearchTitleGroupRatings sends GET /api/search/title-group-ratings/title-group
func (c *Client) SearchTitleGroupRatings(ctx context.Context, params SearchTitleGroupRatingsParams) (*SearchTitleGroupRatings200Response, error) {
	return sendJSON[*SearchTitleGroupRatings200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/title-group-ratings/title-group",
		query: []param{
			{"title_group_id", params.TitleGroupId},
			{"minimum_rating", params.MinimumRating},
			{"maximum_rating", params.MaximumRating},
			{"content", params.Content},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchTitleGroupRatingsSiteWideParams holds the query parameters of SearchTitleGroupRatingsSiteWide
type SearchTitleGroupRatingsSiteWideParams struct {
	UserId           *int32
	MinimumRating    int32
	MaximumRating    int32
	Content          *string
	OrderByColumn    TitleGroupRatingSearchOrderByColumn
	OrderByDirection OrderByDirection
	Page             int32
	PageSize         int32
}

// SearchTitleGroupRatingsSiteWide sends GET /api/search/title-group-ratings
func (c *Client) SearchTitleGroupRatingsSiteWide(ctx context.Context, params SearchTitleGroupRatingsSiteWideParams) (*SearchTitleGroupRatingsSiteWide200Response, error) {
	return sendJSON[*SearchTitleGroupRatingsSiteWide200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/title-group-ratings",
		query: []param{
			{"user_id", params.UserId},
			{"minimum_rating", params.MinimumRating},
			{"maximum_rating", params.MaximumRating},
			{"content", params.Content},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchTitleGroupTagsParams holds the query parameters of SearchTitleGroupTags
type SearchTitleGroupTagsParams struct {
	Name             string
	ShowDeleted      bool // when true, the deleted tags are returned alongside the live ones
	Page             int32
	PageSize         int32
	OrderByColumn    TitleGroupTagSearchOrderByColumn
	OrderByDirection OrderByDirection
}

// SearchTitleGroupTags sends GET /api/search/title-group-tags
func (c *Client) SearchTitleGroupTags(ctx context.Context, params SearchTitleGroupTagsParams) (*SearchTitleGroupTags200Response, error) {
	return sendJSON[*SearchTitleGroupTags200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/title-group-tags",
		query: []param{
			{"name", params.Name},
			{"show_deleted", params.ShowDeleted},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}

// SearchTitleGroupTagsLiteParams holds the query parameters of SearchTitleGroupTagsLite
type SearchTitleGroupTagsLiteParams struct {
	Name     string
	Page     int32
	PageSize int32
}

// SearchTitleGroupTagsLite sends GET /api/search/title-group-tags/lite
func (c *Client) SearchTitleGroupTagsLite(ctx context.Context, params SearchTitleGroupTagsLiteParams) (*SearchTitleGroupTagsLite200Response, error) {
	return sendJSON[*SearchTitleGroupTagsLite200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/title-group-tags/lite",
		query: []param{
			{"name", params.Name},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchTorrentRequestsParams holds the query parameters of SearchTorrentRequests
type SearchTorrentRequestsParams struct {
	TitleGroupName   *string
	Tags             []string
	OrderBy          TorrentRequestSearchOrderBy
	OrderByDirection OrderByDirection
	IncludeFilled    bool
	Page             *int64
	PageSize         *int64
}

// SearchTorrentRequests sends GET /api/search/torrent-requests
func (c *Client) SearchTorrentRequests(ctx context.Context, params SearchTorrentRequestsParams) (*SearchTorrentRequests200Response, error) {
	return sendJSON[*SearchTorrentRequests200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/torrent-requests",
		query: []param{
			{"title_group_name", params.TitleGroupName},
			{"tags[]", params.Tags},
			{"order_by", params.OrderBy},
			{"order_by_direction", params.OrderByDirection},
			{"include_filled", params.IncludeFilled},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchTorrentsParams holds the query parameters of SearchTorrents
type SearchTorrentsParams struct {
	TitleGroupName               *string
	TitleGroupContentType        []ContentType
	TitleGroupCategory           []TitleGroupCategory
	TitleGroupTags               *string
	TitleGroupIncludeEmptyGroups bool
	EditionGroupName             *string
	EditionGroupSource           []Source
	EditionGroupBookFormat       []BookFormat
	EditionGroupIsbn13           *string // hyphens and spaces are ignored
	TorrentVideoResolution       []VideoResolution
	TorrentLanguage              []Language
	TorrentReported              *bool
	TorrentStaffChecked          *bool
	TorrentTrumpable             *bool
	TorrentCreatedById           *int32
	TorrentSnatchedById          *int32
	TorrentCreatedByUsername     *string // resolved into `torrent_created_by_id` by the search handler
	TorrentSnatchedByUsername    *string // resolved into `torrent_snatched_by_id` by the search handler
	TorrentHitAndRunById         *int32  // only the torrents this user has a confirmed hit and run on
	ArtistId                     *int64
	CollageId                    *int32
	SeriesId                     *int64
	UserIdBookmarks              *int64
	Page                         int64
	PageSize                     int64
	OrderByColumn                TorrentSearchOrderByColumn
	OrderByDirection             OrderByDirection
	OrderByPublicRatingDomain    *string // the domain of the website whose ratings are sorted by with `title_group_public_rating` or `title_group_public_rating_votes`, ignored otherwise
}

// SearchTorrents sends GET /api/search/torrents/lite
func (c *Client) SearchTorrents(ctx context.Context, params SearchTorrentsParams) (*SearchTorrents200Response, error) {
	return sendJSON[*SearchTorrents200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/torrents/lite",
		query: []param{
			{"title_group_name", params.TitleGroupName},
			{"title_group_content_type[]", params.TitleGroupContentType},
			{"title_group_category[]", params.TitleGroupCategory},
			{"title_group_tags", params.TitleGroupTags},
			{"title_group_include_empty_groups", params.TitleGroupIncludeEmptyGroups},
			{"edition_group_name", params.EditionGroupName},
			{"edition_group_source[]", params.EditionGroupSource},
			{"edition_group_book_format[]", params.EditionGroupBookFormat},
			{"edition_group_isbn_13", params.EditionGroupIsbn13},
			{"torrent_video_resolution[]", params.TorrentVideoResolution},
			{"torrent_language[]", params.TorrentLanguage},
			{"torrent_reported", params.TorrentReported},
			{"torrent_staff_checked", params.TorrentStaffChecked},
			{"torrent_trumpable", params.TorrentTrumpable},
			{"torrent_created_by_id", params.TorrentCreatedById},
			{"torrent_snatched_by_id", params.TorrentSnatchedById},
			{"torrent_created_by_username", params.TorrentCreatedByUsername},
			{"torrent_snatched_by_username", params.TorrentSnatchedByUsername},
			{"torrent_hit_and_run_by_id", params.TorrentHitAndRunById},
			{"artist_id", params.ArtistId},
			{"collage_id", params.CollageId},
			{"series_id", params.SeriesId},
			{"user_id_bookmarks", params.UserIdBookmarks},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"order_by_public_rating_domain", params.OrderByPublicRatingDomain},
		},
	})
}

// SearchUserTitleGroupCommentsParams holds the query parameters of SearchUserTitleGroupComments
type SearchUserTitleGroupCommentsParams struct {
	CreatedById int32
	Page        int32
	PageSize    int32
}

// SearchUserTitleGroupComments sends GET /api/search/title-group-comments/user
func (c *Client) SearchUserTitleGroupComments(ctx context.Context, params SearchUserTitleGroupCommentsParams) (*SearchUserTitleGroupComments200Response, error) {
	return sendJSON[*SearchUserTitleGroupComments200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/title-group-comments/user",
		query: []param{
			{"created_by_id", params.CreatedById},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchUserTorrentRequestCommentsParams holds the query parameters of SearchUserTorrentRequestComments
type SearchUserTorrentRequestCommentsParams struct {
	CreatedById int32
	Page        int32
	PageSize    int32
}

// SearchUserTorrentRequestComments sends GET /api/search/torrent-request-comments/user
func (c *Client) SearchUserTorrentRequestComments(ctx context.Context, params SearchUserTorrentRequestCommentsParams) (*SearchUserTorrentRequestComments200Response, error) {
	return sendJSON[*SearchUserTorrentRequestComments200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/torrent-request-comments/user",
		query: []param{
			{"created_by_id", params.CreatedById},
			{"page", params.Page},
			{"page_size", params.PageSize},
		},
	})
}

// SearchUsers sends POST /api/search/users
func (c *Client) SearchUsers(ctx context.Context, searchUsersQuery SearchUsersQuery) (*SearchUsers200Response, error) {
	return sendJSON[*SearchUsers200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/search/users",
		body:   searchUsersQuery,
	})
}

// SearchUsersLiteParams holds the query parameters of SearchUsersLite
type SearchUsersLiteParams struct {
	Username string
}

// SearchUsersLite sends GET /api/search/users/lite
func (c *Client) SearchUsersLite(ctx context.Context, params SearchUsersLiteParams) (*SearchUsersLite200Response, error) {
	return sendJSON[*SearchUsersLite200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/users/lite",
		query: []param{
			{"username", params.Username},
		},
	})
}

// SearchWikiArticlesParams holds the query parameters of SearchWikiArticles
type SearchWikiArticlesParams struct {
	SearchString     string
	TitleOnly        bool
	Page             int32
	PageSize         int32
	OrderByColumn    WikiSearchOrderByColumn
	OrderByDirection OrderByDirection
}

// SearchWikiArticles sends GET /api/search/wiki
func (c *Client) SearchWikiArticles(ctx context.Context, params SearchWikiArticlesParams) (*SearchWikiArticles200Response, error) {
	return sendJSON[*SearchWikiArticles200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/search/wiki",
		query: []param{
			{"search_string", params.SearchString},
			{"title_only", params.TitleOnly},
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
		},
	})
}
