namespace Arcadia.ApiClient;

public sealed record NotificationHitAndRun
{
    /// <summary>when it was confirmed, or will be if the torrent is not seeded again until then</summary>
    [JsonPropertyName("confirmation_at")]
    public required DateTimeOffset ConfirmationAt { get; init; }

    /// <summary>false when it is still pending</summary>
    [JsonPropertyName("confirmed")]
    public required bool Confirmed { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    /// <summary>in seconds</summary>
    [JsonPropertyName("missing_seed_time")]
    public required long MissingSeedTime { get; init; }

    [JsonPropertyName("read_status")]
    public required bool ReadStatus { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("title_group_name")]
    public required string TitleGroupName { get; init; }

    [JsonPropertyName("torrent_id")]
    public required int TorrentId { get; init; }
}
