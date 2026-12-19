namespace Arcadia.ApiClient;

public sealed record SearchWikiArticles200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsWikiSearchResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
