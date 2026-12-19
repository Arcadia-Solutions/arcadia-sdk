namespace Arcadia.ApiClient;

public sealed record SearchForum200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsForumSearchResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
