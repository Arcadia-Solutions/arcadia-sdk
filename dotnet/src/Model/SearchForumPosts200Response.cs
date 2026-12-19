namespace Arcadia.ApiClient;

public sealed record SearchForumPosts200Response
{
    [JsonPropertyName("data")]
    public required PaginatedResultsForumPostWithLocation Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
