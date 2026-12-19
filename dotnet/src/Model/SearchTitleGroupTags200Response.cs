namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupTags200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTitleGroupTagEnriched Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
