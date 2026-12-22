namespace Arcadia.ApiClient;

/// <summary>The notification tabs whose notifications can all be marked as read at once</summary>
[JsonConverter(typeof(JsonStringEnumConverter<NotificationKind>))]
public enum NotificationKind
{
    [JsonStringEnumMemberName("mentions")]
    Mentions,
    [JsonStringEnumMemberName("forum_sub_category_threads")]
    ForumSubCategoryThreads,
    [JsonStringEnumMemberName("forum_thread_posts")]
    ForumThreadPosts,
    [JsonStringEnumMemberName("title_group_comments")]
    TitleGroupComments,
    [JsonStringEnumMemberName("title_group_torrents")]
    TitleGroupTorrents,
    [JsonStringEnumMemberName("reseed_requests")]
    ReseedRequests,
    [JsonStringEnumMemberName("artist_title_groups")]
    ArtistTitleGroups,
    [JsonStringEnumMemberName("collages")]
    Collages,
    [JsonStringEnumMemberName("torrent_request_comments")]
    TorrentRequestComments,
    [JsonStringEnumMemberName("torrent_deletions")]
    TorrentDeletions,
    [JsonStringEnumMemberName("hit_and_runs")]
    HitAndRuns,
}
