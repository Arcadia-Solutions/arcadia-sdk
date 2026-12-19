namespace Arcadia.ApiClient;

public sealed record SearchCollages200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsCollageSearchResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
