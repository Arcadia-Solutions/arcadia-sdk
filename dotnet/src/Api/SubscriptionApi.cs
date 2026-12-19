namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task CreateArtistTitleGroupsSubscriptionAsync(long artistId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/subscriptions/artist-title-groups")
        {
            Query =
            [
                ("artist_id", artistId),
            ],
        }, cancellationToken);

    public Task CreateCollageSubscriptionAsync(long collageId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/subscriptions/collages")
        {
            Query =
            [
                ("collage_id", collageId),
            ],
        }, cancellationToken);

    public Task CreateForumSubCategoryThreadsSubscriptionAsync(int forumSubCategoryId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/subscriptions/forum-sub-category-threads")
        {
            Query =
            [
                ("forum_sub_category_id", forumSubCategoryId),
            ],
        }, cancellationToken);

    public Task CreateForumThreadPostsSubscriptionAsync(long threadId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/subscriptions/forum-thread-posts")
        {
            Query =
            [
                ("thread_id", threadId),
            ],
        }, cancellationToken);

    public Task CreateTitleGroupCommentsSubscriptionAsync(int titleGroupId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/subscriptions/title-group-comments")
        {
            Query =
            [
                ("title_group_id", titleGroupId),
            ],
        }, cancellationToken);

    public Task CreateTitleGroupTorrentsSubscriptionAsync(int titleGroupId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/subscriptions/title-group-torrents")
        {
            Query =
            [
                ("title_group_id", titleGroupId),
            ],
        }, cancellationToken);

    public Task CreateTorrentRequestCommentsSubscriptionAsync(long torrentRequestId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/subscriptions/torrent-request-comments")
        {
            Query =
            [
                ("torrent_request_id", torrentRequestId),
            ],
        }, cancellationToken);

    public Task<GetArtistTitleGroupsSubscriptions200Response> GetArtistTitleGroupsSubscriptionsAsync(int page, int pageSize, SubscriptionOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetArtistTitleGroupsSubscriptions200Response>(new("GET", "/api/subscriptions/artist-title-groups")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task<GetCollageSubscriptions200Response> GetCollageSubscriptionsAsync(int page, int pageSize, SubscriptionOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetCollageSubscriptions200Response>(new("GET", "/api/subscriptions/collages")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task<GetForumSubCategoryThreadsSubscriptions200Response> GetForumSubCategoryThreadsSubscriptionsAsync(int page, int pageSize, SubscriptionOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForumSubCategoryThreadsSubscriptions200Response>(new("GET", "/api/subscriptions/forum-sub-category-threads")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task<GetForumThreadPostsSubscriptions200Response> GetForumThreadPostsSubscriptionsAsync(int page, int pageSize, SubscriptionOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForumThreadPostsSubscriptions200Response>(new("GET", "/api/subscriptions/forum-thread-posts")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task<GetTitleGroupCommentsSubscriptions200Response> GetTitleGroupCommentsSubscriptionsAsync(int page, int pageSize, SubscriptionOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTitleGroupCommentsSubscriptions200Response>(new("GET", "/api/subscriptions/title-group-comments")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task<GetTitleGroupCommentsSubscriptions200Response> GetTitleGroupTorrentsSubscriptionsAsync(int page, int pageSize, SubscriptionOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTitleGroupCommentsSubscriptions200Response>(new("GET", "/api/subscriptions/title-group-torrents")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task<SearchTorrentRequests200Response> GetTorrentRequestCommentsSubscriptionsAsync(int page, int pageSize, SubscriptionOrderByColumn orderByColumn, OrderByDirection orderByDirection, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchTorrentRequests200Response>(new("GET", "/api/subscriptions/torrent-request-comments")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);

    public Task RemoveArtistTitleGroupsSubscriptionAsync(long artistId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/subscriptions/artist-title-groups")
        {
            Query =
            [
                ("artist_id", artistId),
            ],
        }, cancellationToken);

    public Task RemoveCollageSubscriptionAsync(long collageId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/subscriptions/collages")
        {
            Query =
            [
                ("collage_id", collageId),
            ],
        }, cancellationToken);

    public Task RemoveForumSubCategoryThreadsSubscriptionAsync(int forumSubCategoryId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/subscriptions/forum-sub-category-threads")
        {
            Query =
            [
                ("forum_sub_category_id", forumSubCategoryId),
            ],
        }, cancellationToken);

    public Task RemoveForumThreadPostsSubscriptionAsync(long threadId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/subscriptions/forum-thread-posts")
        {
            Query =
            [
                ("thread_id", threadId),
            ],
        }, cancellationToken);

    public Task RemoveTitleGroupCommentsSubscriptionAsync(int titleGroupId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/subscriptions/title-group-comments")
        {
            Query =
            [
                ("title_group_id", titleGroupId),
            ],
        }, cancellationToken);

    public Task RemoveTitleGroupTorrentsSubscriptionAsync(int titleGroupId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/subscriptions/title-group-torrents")
        {
            Query =
            [
                ("title_group_id", titleGroupId),
            ],
        }, cancellationToken);

    public Task RemoveTorrentRequestCommentsSubscriptionAsync(long torrentRequestId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/subscriptions/torrent-request-comments")
        {
            Query =
            [
                ("torrent_request_id", torrentRequestId),
            ],
        }, cancellationToken);
}
