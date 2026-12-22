namespace Arcadia.ApiClient;

public sealed record PublicProfile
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
    public required PublicUser User { get; init; }

    /// <summary>the confirmed ones, only sent to the user themselves and to the users who can see foreign hit and runs, not set when the hit and runs are disabled</summary>
    [JsonPropertyName("hit_and_runs")]
    public long? HitAndRuns { get; init; }

    /// <summary>only sent to the users who can see foreign invitations</summary>
    [JsonPropertyName("invite_info")]
    public InviteInfo? InviteInfo { get; init; }
}
