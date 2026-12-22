namespace Arcadia.ApiClient;

public sealed record Profile
{
    [JsonPropertyName("earned_badges")]
    public required List<UserEarnedBadgeWithDetails> EarnedBadges { get; init; }

    [JsonPropertyName("last_five_snatched_torrents")]
    public required List<TitleGroupHierarchyLite> LastFiveSnatchedTorrents { get; init; }

    [JsonPropertyName("last_five_uploaded_torrents")]
    public required List<TitleGroupHierarchyLite> LastFiveUploadedTorrents { get; init; }

    [JsonPropertyName("torrent_clients")]
    public required List<TorrentClient> TorrentClients { get; init; }

    [JsonPropertyName("user")]
    public required User User { get; init; }

    [JsonPropertyName("user_warnings")]
    public required List<UserWarning> UserWarnings { get; init; }

    /// <summary>the confirmed ones, not set when the hit and runs are disabled</summary>
    [JsonPropertyName("hit_and_runs")]
    public long? HitAndRuns { get; init; }
}
