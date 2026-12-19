namespace Arcadia.ApiClient;

public sealed record EditForumThread200Response
{
    [JsonPropertyName("data")]
    public required ForumThreadEnriched Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
