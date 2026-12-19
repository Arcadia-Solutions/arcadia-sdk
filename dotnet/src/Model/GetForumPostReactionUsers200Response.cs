namespace Arcadia.ApiClient;

public sealed record GetForumPostReactionUsers200Response
{
    [JsonPropertyName("data")]
    public required List<ForumPostReactionUsers> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
