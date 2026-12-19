namespace Arcadia.ApiClient;

public sealed record GetForumThreadPostsSubscriptions200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsForumThreadSubscription Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
