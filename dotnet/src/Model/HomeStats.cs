namespace Arcadia.ApiClient;

public sealed record HomeStats
{
    [JsonPropertyName("artists")]
    public required long Artists { get; init; }

    [JsonPropertyName("collages")]
    public required long Collages { get; init; }

    [JsonPropertyName("enabled_users")]
    public required long EnabledUsers { get; init; }

    [JsonPropertyName("forum_posts")]
    public required long ForumPosts { get; init; }

    [JsonPropertyName("forum_threads")]
    public required long ForumThreads { get; init; }

    [JsonPropertyName("leechers")]
    public required long Leechers { get; init; }

    [JsonPropertyName("peers")]
    public required long Peers { get; init; }

    [JsonPropertyName("seeders")]
    public required long Seeders { get; init; }

    [JsonPropertyName("series")]
    public required long Series { get; init; }

    [JsonPropertyName("snatches")]
    public required long Snatches { get; init; }

    [JsonPropertyName("title_group_comments")]
    public required long TitleGroupComments { get; init; }

    [JsonPropertyName("title_group_ratings")]
    public required long TitleGroupRatings { get; init; }

    [JsonPropertyName("titles")]
    public required long Titles { get; init; }

    [JsonPropertyName("torrent_request_comments")]
    public required long TorrentRequestComments { get; init; }

    [JsonPropertyName("torrent_requests")]
    public required long TorrentRequests { get; init; }

    [JsonPropertyName("torrent_requests_filled")]
    public required long TorrentRequestsFilled { get; init; }

    [JsonPropertyName("torrents")]
    public required long Torrents { get; init; }

    [JsonPropertyName("users_active_this_month")]
    public required long UsersActiveThisMonth { get; init; }

    [JsonPropertyName("users_active_this_week")]
    public required long UsersActiveThisWeek { get; init; }

    [JsonPropertyName("users_active_today")]
    public required long UsersActiveToday { get; init; }
}
