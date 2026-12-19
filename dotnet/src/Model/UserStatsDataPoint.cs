namespace Arcadia.ApiClient;

public sealed record UserStatsDataPoint
{
    [JsonPropertyName("count")]
    public required long Count { get; init; }

    [JsonPropertyName("period")]
    public required DateTimeOffset Period { get; init; }
}
