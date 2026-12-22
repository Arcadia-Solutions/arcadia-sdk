namespace Arcadia.ApiClient;

public sealed record Notifications
{
    [JsonPropertyName("announce_errors")]
    public required List<NotificationAnnounceError> AnnounceErrors { get; init; }

    [JsonPropertyName("artist_title_groups")]
    public required List<NotificationArtistTitleGroup> ArtistTitleGroups { get; init; }

    [JsonPropertyName("collages")]
    public required List<NotificationCollage> Collages { get; init; }

    [JsonPropertyName("forum_sub_category_threads")]
    public required List<NotificationForumSubCategoryThread> ForumSubCategoryThreads { get; init; }

    [JsonPropertyName("forum_thread_posts")]
    public required List<NotificationForumThreadPost> ForumThreadPosts { get; init; }

    [JsonPropertyName("hit_and_runs")]
    public required List<NotificationHitAndRun> HitAndRuns { get; init; }

    [JsonPropertyName("mentions")]
    public required List<NotificationMention> Mentions { get; init; }

    [JsonPropertyName("reseed_requests")]
    public required List<NotificationReseedRequest> ReseedRequests { get; init; }

    [JsonPropertyName("staff_pm_messages")]
    public required List<NotificationStaffPmMessage> StaffPmMessages { get; init; }

    [JsonPropertyName("title_group_comments")]
    public required List<NotificationTitleGroupComment> TitleGroupComments { get; init; }

    [JsonPropertyName("title_group_torrents")]
    public required List<NotificationTitleGroupTorrent> TitleGroupTorrents { get; init; }

    [JsonPropertyName("torrent_deletions")]
    public required List<NotificationTorrentDeletion> TorrentDeletions { get; init; }

    [JsonPropertyName("torrent_request_comments")]
    public required List<NotificationTorrentRequestComment> TorrentRequestComments { get; init; }
}
