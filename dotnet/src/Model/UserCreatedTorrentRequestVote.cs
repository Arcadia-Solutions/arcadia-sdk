namespace Arcadia.ApiClient;

public sealed record UserCreatedTorrentRequestVote
{
    [JsonPropertyName("bounty_bonus_points")]
    public required long BountyBonusPoints { get; init; }

    [JsonPropertyName("bounty_upload")]
    public required long BountyUpload { get; init; }

    [JsonPropertyName("torrent_request_id")]
    public required long TorrentRequestId { get; init; }
}
