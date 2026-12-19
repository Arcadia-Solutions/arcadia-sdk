namespace Arcadia.ApiClient;

public sealed record GetForumThread200Response
{
    [JsonPropertyName("data")]
    public required ForumThreadEnrichedHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
