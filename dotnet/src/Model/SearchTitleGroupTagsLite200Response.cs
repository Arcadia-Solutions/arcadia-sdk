namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupTagsLite200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTitleGroupTagLite Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
