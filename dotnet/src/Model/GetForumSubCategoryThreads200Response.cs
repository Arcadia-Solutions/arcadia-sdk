namespace Arcadia.ApiClient;

public sealed record GetForumSubCategoryThreads200Response
{
    [JsonPropertyName("data")]
    public required ForumSubCategoryHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
