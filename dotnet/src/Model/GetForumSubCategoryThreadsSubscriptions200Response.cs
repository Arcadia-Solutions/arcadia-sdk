namespace Arcadia.ApiClient;

public sealed record GetForumSubCategoryThreadsSubscriptions200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsForumSubCategorySubscription Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
