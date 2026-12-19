namespace Arcadia.ApiClient;

public sealed record GetForumThreadPosts200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsForumPostHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
