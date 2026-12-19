namespace Arcadia.ApiClient;

public sealed record SearchTorrents200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTitleGroupHierarchyLite Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
