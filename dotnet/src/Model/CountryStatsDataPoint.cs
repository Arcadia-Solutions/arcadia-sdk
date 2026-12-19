namespace Arcadia.ApiClient;

public sealed record CountryStatsDataPoint
{
    [JsonPropertyName("count")]
    public required long Count { get; init; }

    /// <summary>ISO 3166-1 alpha-2</summary>
    [JsonPropertyName("country_code")]
    public required string CountryCode { get; init; }
}
