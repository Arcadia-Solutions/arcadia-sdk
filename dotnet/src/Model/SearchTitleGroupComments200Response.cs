namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupComments200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTitleGroupCommentSearchResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
