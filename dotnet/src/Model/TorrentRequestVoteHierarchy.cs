namespace Arcadia.ApiClient;

public sealed record TorrentRequestVoteHierarchy
{
    [JsonPropertyName("bounty_bonus_points")]
    public required long BountyBonusPoints { get; init; }

    [JsonPropertyName("bounty_upload")]
    public required long BountyUpload { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLite CreatedBy { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("torrent_request_id")]
    public required long TorrentRequestId { get; init; }
}
