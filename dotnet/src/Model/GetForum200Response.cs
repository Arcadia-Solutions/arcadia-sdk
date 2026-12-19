namespace Arcadia.ApiClient;

public sealed record GetForum200Response
{
    [JsonPropertyName("data")]
    public required ForumOverview Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
