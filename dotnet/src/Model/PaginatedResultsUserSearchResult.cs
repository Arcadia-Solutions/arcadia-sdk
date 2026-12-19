namespace Arcadia.ApiClient;

public sealed record PaginatedResultsUserSearchResult
{
    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("results")]
    public required List<PaginatedResultsUserSearchResultResultsInner> Results { get; init; }

    [JsonPropertyName("total_items")]
    public required long TotalItems { get; init; }
}
