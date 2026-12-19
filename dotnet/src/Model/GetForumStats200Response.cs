namespace Arcadia.ApiClient;

public sealed record GetForumStats200Response
{
    [JsonPropertyName("data")]
    public required ForumStatsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
