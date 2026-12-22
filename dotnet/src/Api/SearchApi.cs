namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<SearchArtists200Response> SearchArtistsAsync(int page, int pageSize, ArtistSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, string? name = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchArtists200Response>(new("GET", "/api/search/artists")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("name", name),
            ],
        }, cancellationToken);

    public Task<SearchArtistsLite200Response> SearchArtistsLiteAsync(string name, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchArtistsLite200Response>(new("GET", "/api/search/artists/lite")
        {
            Query =
            [
                ("name", name),
            ],
        }, cancellationToken);

    public Task<SearchCollages200Response> SearchCollagesAsync(int page, int pageSize, CollageSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, string? name = null, List<string>? tags = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchCollages200Response>(new("GET", "/api/search/collages")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("name", name),
                ("tags[]", tags),
            ],
        }, cancellationToken);

    public Task<SearchCollagesLite200Response> SearchCollagesLiteAsync(string name, int resultsAmount, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchCollagesLite200Response>(new("GET", "/api/search/collages/lite")
        {
            Query =
            [
                ("name", name),
                ("results_amount", resultsAmount),
            ],
        }, cancellationToken);

    public Task<SearchConversations200Response> SearchConversationsAsync(bool searchTitlesOnly, int page, int pageSize, ConversationSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, bool allConversations, string? searchTerm = null, int? userId = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchConversations200Response>(new("GET", "/api/search/conversations")
        {
            Query =
            [
                ("search_titles_only", searchTitlesOnly),
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("all_conversations", allConversations),
                ("search_term", searchTerm),
                ("user_id", userId),
            ],
        }, cancellationToken);

    public Task<SearchForum200Response> SearchForumAsync(int page, int pageSize, string? threadName = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchForum200Response>(new("GET", "/api/search/forum")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("thread_name", threadName),
            ],
        }, cancellationToken);

    public Task<SearchForumPosts200Response> SearchForumPostsAsync(int createdById, int page, int pageSize, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchForumPosts200Response>(new("GET", "/api/search/forum/posts")
        {
            Query =
            [
                ("created_by_id", createdById),
                ("page", page),
                ("page_size", pageSize),
            ],
        }, cancellationToken);

    public Task<SearchSeries200Response> SearchSeriesAsync(SeriesSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, int page, int pageSize, string? name = null, List<string>? tags = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchSeries200Response>(new("GET", "/api/search/series")
        {
            Query =
            [
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("page", page),
                ("page_size", pageSize),
                ("name", name),
                ("tags[]", tags),
            ],
        }, cancellationToken);

    public Task<SearchSeriesLite200Response> SearchSeriesLiteAsync(string name, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchSeriesLite200Response>(new("GET", "/api/search/series/lite")
        {
            Query =
            [
                ("name", name),
            ],
        }, cancellationToken);

    public Task<SearchTitleGroupComments200Response> SearchTitleGroupCommentsAsync(int page, int pageSize, string? content = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTitleGroupComments200Response>(new("GET", "/api/search/title-group-comments")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("content", content),
            ],
        }, cancellationToken);

    public Task<SearchTitleGroupInfo200Response> SearchTitleGroupInfoAsync(string name, ContentType? contentType = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTitleGroupInfo200Response>(new("GET", "/api/search/title-groups/lite")
        {
            Query =
            [
                ("name", name),
                ("content_type", contentType),
            ],
        }, cancellationToken);

    public Task<SearchTitleGroupRatings200Response> SearchTitleGroupRatingsAsync(int titleGroupId, int minimumRating, int maximumRating, string content, TitleGroupRatingSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, int page, int pageSize, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTitleGroupRatings200Response>(new("GET", "/api/search/title-group-ratings/title-group")
        {
            Query =
            [
                ("title_group_id", titleGroupId),
                ("minimum_rating", minimumRating),
                ("maximum_rating", maximumRating),
                ("content", content),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("page", page),
                ("page_size", pageSize),
            ],
        }, cancellationToken);

    public Task<SearchTitleGroupRatingsSiteWide200Response> SearchTitleGroupRatingsSiteWideAsync(int minimumRating, int maximumRating, TitleGroupRatingSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, int page, int pageSize, int? userId = null, string? content = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTitleGroupRatingsSiteWide200Response>(new("GET", "/api/search/title-group-ratings")
        {
            Query =
            [
                ("minimum_rating", minimumRating),
                ("maximum_rating", maximumRating),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("page", page),
                ("page_size", pageSize),
                ("user_id", userId),
                ("content", content),
            ],
        }, cancellationToken);

    public Task<SearchTitleGroupTags200Response> SearchTitleGroupTagsAsync(string name, bool showDeleted, int page, int pageSize, TitleGroupTagSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTitleGroupTags200Response>(new("GET", "/api/search/title-group-tags")
        {
            Query =
            [
                ("name", name),
                ("show_deleted", showDeleted),
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task<SearchTitleGroupTagsLite200Response> SearchTitleGroupTagsLiteAsync(string name, int page, int pageSize, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTitleGroupTagsLite200Response>(new("GET", "/api/search/title-group-tags/lite")
        {
            Query =
            [
                ("name", name),
                ("page", page),
                ("page_size", pageSize),
            ],
        }, cancellationToken);

    public Task<SearchTorrentRequests200Response> SearchTorrentRequestsAsync(TorrentRequestSearchOrderBy orderBy, OrderByDirection orderByDirection, bool includeFilled, string? titleGroupName = null, List<string>? tags = null, long? page = null, long? pageSize = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTorrentRequests200Response>(new("GET", "/api/search/torrent-requests")
        {
            Query =
            [
                ("order_by", orderBy),
                ("order_by_direction", orderByDirection),
                ("include_filled", includeFilled),
                ("title_group_name", titleGroupName),
                ("tags[]", tags),
                ("page", page),
                ("page_size", pageSize),
            ],
        }, cancellationToken);

    public Task<SearchTorrents200Response> SearchTorrentsAsync(bool titleGroupIncludeEmptyGroups, long page, long pageSize, TorrentSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, string? titleGroupName = null, List<ContentType>? titleGroupContentType = null, List<TitleGroupCategory>? titleGroupCategory = null, string? titleGroupTags = null, string? editionGroupName = null, List<Source>? editionGroupSource = null, List<BookFormat>? editionGroupBookFormat = null, string? editionGroupIsbn13 = null, List<VideoResolution>? torrentVideoResolution = null, List<Language>? torrentLanguage = null, bool? torrentReported = null, bool? torrentStaffChecked = null, bool? torrentTrumpable = null, int? torrentCreatedById = null, int? torrentSnatchedById = null, string? torrentCreatedByUsername = null, string? torrentSnatchedByUsername = null, int? torrentHitAndRunById = null, long? artistId = null, int? collageId = null, long? seriesId = null, long? userIdBookmarks = null, string? orderByPublicRatingDomain = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTorrents200Response>(new("GET", "/api/search/torrents/lite")
        {
            Query =
            [
                ("title_group_include_empty_groups", titleGroupIncludeEmptyGroups),
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("title_group_name", titleGroupName),
                ("title_group_content_type[]", titleGroupContentType),
                ("title_group_category[]", titleGroupCategory),
                ("title_group_tags", titleGroupTags),
                ("edition_group_name", editionGroupName),
                ("edition_group_source[]", editionGroupSource),
                ("edition_group_book_format[]", editionGroupBookFormat),
                ("edition_group_isbn_13", editionGroupIsbn13),
                ("torrent_video_resolution[]", torrentVideoResolution),
                ("torrent_language[]", torrentLanguage),
                ("torrent_reported", torrentReported),
                ("torrent_staff_checked", torrentStaffChecked),
                ("torrent_trumpable", torrentTrumpable),
                ("torrent_created_by_id", torrentCreatedById),
                ("torrent_snatched_by_id", torrentSnatchedById),
                ("torrent_created_by_username", torrentCreatedByUsername),
                ("torrent_snatched_by_username", torrentSnatchedByUsername),
                ("torrent_hit_and_run_by_id", torrentHitAndRunById),
                ("artist_id", artistId),
                ("collage_id", collageId),
                ("series_id", seriesId),
                ("user_id_bookmarks", userIdBookmarks),
                ("order_by_public_rating_domain", orderByPublicRatingDomain),
            ],
        }, cancellationToken);

    public Task<SearchUserTitleGroupComments200Response> SearchUserTitleGroupCommentsAsync(int createdById, int page, int pageSize, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchUserTitleGroupComments200Response>(new("GET", "/api/search/title-group-comments/user")
        {
            Query =
            [
                ("created_by_id", createdById),
                ("page", page),
                ("page_size", pageSize),
            ],
        }, cancellationToken);

    public Task<SearchUserTorrentRequestComments200Response> SearchUserTorrentRequestCommentsAsync(int createdById, int page, int pageSize, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchUserTorrentRequestComments200Response>(new("GET", "/api/search/torrent-request-comments/user")
        {
            Query =
            [
                ("created_by_id", createdById),
                ("page", page),
                ("page_size", pageSize),
            ],
        }, cancellationToken);

    public Task<SearchUsers200Response> SearchUsersAsync(SearchUsersQuery searchUsersQuery, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchUsers200Response>(new("POST", "/api/search/users")
        {
            Body = searchUsersQuery,
        }, cancellationToken);

    public Task<SearchUsersLite200Response> SearchUsersLiteAsync(string username, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchUsersLite200Response>(new("GET", "/api/search/users/lite")
        {
            Query =
            [
                ("username", username),
            ],
        }, cancellationToken);

    public Task<SearchWikiArticles200Response> SearchWikiArticlesAsync(string searchString, bool titleOnly, int page, int pageSize, WikiSearchOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchWikiArticles200Response>(new("GET", "/api/search/wiki")
        {
            Query =
            [
                ("search_string", searchString),
                ("title_only", titleOnly),
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);
}
