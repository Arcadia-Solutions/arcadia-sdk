namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupAppliedTags200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTitleGroupAppliedTag Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
