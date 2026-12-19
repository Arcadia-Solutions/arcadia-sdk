namespace Arcadia.ApiClient;

public sealed record NotificationAnnounceError
{
    [JsonPropertyName("error_code")]
    public required AnnounceErrorCode ErrorCode { get; init; }

    [JsonPropertyName("first_seen_at")]
    public required DateTimeOffset FirstSeenAt { get; init; }

    /// <summary>hex encoded</summary>
    [JsonPropertyName("info_hash")]
    public required string InfoHash { get; init; }

    [JsonPropertyName("last_seen_at")]
    public required DateTimeOffset LastSeenAt { get; init; }

    [JsonPropertyName("occurrences")]
    public required long Occurrences { get; init; }

    [JsonPropertyName("title_group_id")]
    public int? TitleGroupId { get; init; }

    [JsonPropertyName("title_group_name")]
    public string? TitleGroupName { get; init; }

    /// <summary>None when the info_hash is not known by the tracker</summary>
    [JsonPropertyName("torrent_id")]
    public int? TorrentId { get; init; }
}
