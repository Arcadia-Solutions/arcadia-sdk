namespace Arcadia.ApiClient;

public sealed record TorrentStatsDataPoint
{
    /// <summary>uploads</summary>
    [JsonPropertyName("count")]
    public required long Count { get; init; }

    [JsonPropertyName("period")]
    public required DateTimeOffset Period { get; init; }

    /// <summary>sum of the sizes of the snatched torrents</summary>
    [JsonPropertyName("snatched_size")]
    public required long SnatchedSize { get; init; }

    [JsonPropertyName("snatches")]
    public required long Snatches { get; init; }

    [JsonPropertyName("total_size")]
    public required long TotalSize { get; init; }

    [JsonPropertyName("attribute_value")]
    public string? AttributeValue { get; init; }
}
