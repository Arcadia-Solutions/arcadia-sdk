namespace Arcadia.ApiClient;

public sealed record GetUserStats200Response
{
    [JsonPropertyName("data")]
    public required UserStatsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
