namespace Arcadia.ApiClient;

public sealed record SeriesSearchResponse
{
    [JsonPropertyName("results")]
    public required List<SeriesSearchResult> Results { get; init; }

    [JsonPropertyName("total_items")]
    public required long TotalItems { get; init; }
}
