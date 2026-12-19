namespace Arcadia.ApiClient;

public sealed record NotificationReseedRequest
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    /// <summary>True once the recipient has marked every request for this torrent as read.</summary>
    [JsonPropertyName("read_status")]
    public required bool ReadStatus { get; init; }

    /// <summary>Every user who has requested a reseed for this torrent (one line per torrent).</summary>
    [JsonPropertyName("requested_by")]
    public required List<UserLite> RequestedBy { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("title_group_name")]
    public required string TitleGroupName { get; init; }

    [JsonPropertyName("torrent_id")]
    public required int TorrentId { get; init; }
}
