namespace Arcadia.ApiClient;

public sealed record GetTitleGroupCommentsSubscriptions200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsTitleGroupSubscription Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
