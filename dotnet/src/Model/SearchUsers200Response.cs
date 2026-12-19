namespace Arcadia.ApiClient;

public sealed record SearchUsers200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsUserSearchResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
