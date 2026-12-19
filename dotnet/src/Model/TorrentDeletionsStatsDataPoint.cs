namespace Arcadia.ApiClient;

public sealed record TorrentDeletionsStatsDataPoint
{
    [JsonPropertyName("count")]
    public required long Count { get; init; }

    [JsonPropertyName("duplicate")]
    public required long Duplicate { get; init; }

    [JsonPropertyName("other")]
    public required long Other { get; init; }

    [JsonPropertyName("period")]
    public required DateTimeOffset Period { get; init; }

    [JsonPropertyName("trumped")]
    public required long Trumped { get; init; }
}
