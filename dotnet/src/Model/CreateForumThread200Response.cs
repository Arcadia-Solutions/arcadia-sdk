namespace Arcadia.ApiClient;

public sealed record CreateForumThread200Response
{
    [JsonPropertyName("data")]
    public required ForumThread Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
