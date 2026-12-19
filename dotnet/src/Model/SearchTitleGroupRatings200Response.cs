namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupRatings200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTitleGroupRatingHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
