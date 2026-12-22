namespace Arcadia.ApiClient;

public sealed record NotificationCounts
{
    [JsonPropertyName("announce_errors")]
    public required int AnnounceErrors { get; init; }

    [JsonPropertyName("announcements")]
    public required int Announcements { get; init; }

    [JsonPropertyName("artist_title_groups")]
    public required int ArtistTitleGroups { get; init; }

    [JsonPropertyName("collages")]
    public required int Collages { get; init; }

    [JsonPropertyName("conversations")]
    public required int Conversations { get; init; }

    [JsonPropertyName("forum_sub_category_threads")]
    public required int ForumSubCategoryThreads { get; init; }

    [JsonPropertyName("forum_thread_posts")]
    public required int ForumThreadPosts { get; init; }

    [JsonPropertyName("hit_and_runs")]
    public required int HitAndRuns { get; init; }

    [JsonPropertyName("mentions")]
    public required int Mentions { get; init; }

    [JsonPropertyName("reseed_requests")]
    public required int ReseedRequests { get; init; }

    [JsonPropertyName("staff_pm_messages")]
    public required int StaffPmMessages { get; init; }

    [JsonPropertyName("title_group_comments")]
    public required int TitleGroupComments { get; init; }

    [JsonPropertyName("title_group_torrents")]
    public required int TitleGroupTorrents { get; init; }

    [JsonPropertyName("torrent_deletions")]
    public required int TorrentDeletions { get; init; }

    [JsonPropertyName("torrent_request_comments")]
    public required int TorrentRequestComments { get; init; }
}
