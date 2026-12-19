namespace Arcadia.ApiClient;

public sealed record TorrentClientStatsDataPoint
{
    [JsonPropertyName("client")]
    public required string VarClient { get; init; }

    [JsonPropertyName("count")]
    public required long Count { get; init; }
}
