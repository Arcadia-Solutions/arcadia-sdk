namespace Arcadia.ApiClient;

public sealed record PaginatedResultsCollageSearchResult
{
    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("results")]
    public required List<PaginatedResultsCollageSearchResultResultsInner> Results { get; init; }

    [JsonPropertyName("total_items")]
    public required long TotalItems { get; init; }
}
