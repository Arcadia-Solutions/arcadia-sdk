namespace Arcadia.ApiClient;

public sealed record EditForumSubCategory200Response
{
    [JsonPropertyName("data")]
    public required ForumSubCategory Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
