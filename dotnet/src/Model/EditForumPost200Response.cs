namespace Arcadia.ApiClient;

public sealed record EditForumPost200Response
{
    [JsonPropertyName("data")]
    public required ForumPost Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
