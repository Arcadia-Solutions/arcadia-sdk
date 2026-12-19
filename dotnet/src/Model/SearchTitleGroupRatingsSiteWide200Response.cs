namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupRatingsSiteWide200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTitleGroupRatingWithTitleGroup Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
