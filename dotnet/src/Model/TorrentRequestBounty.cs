namespace Arcadia.ApiClient;

public sealed record TorrentRequestBounty
{
    [JsonPropertyName("bonus_points")]
    public required long BonusPoints { get; init; }

    [JsonPropertyName("upload")]
    public required long Upload { get; init; }
}
