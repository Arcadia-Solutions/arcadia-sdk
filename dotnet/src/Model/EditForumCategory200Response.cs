namespace Arcadia.ApiClient;

public sealed record EditForumCategory200Response
{
    [JsonPropertyName("data")]
    public required ForumCategory Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
