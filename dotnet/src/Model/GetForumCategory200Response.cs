namespace Arcadia.ApiClient;

public sealed record GetForumCategory200Response
{
    [JsonPropertyName("data")]
    public required ForumCategoryEnriched Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
