namespace Arcadia.ApiClient;

public sealed record ForumStatsDataPoint
{
    [JsonPropertyName("count")]
    public required long Count { get; init; }

    [JsonPropertyName("period")]
    public required DateTimeOffset Period { get; init; }

    [JsonPropertyName("total_content_length")]
    public required long TotalContentLength { get; init; }

    [JsonPropertyName("attribute_value")]
    public string? AttributeValue { get; init; }
}
