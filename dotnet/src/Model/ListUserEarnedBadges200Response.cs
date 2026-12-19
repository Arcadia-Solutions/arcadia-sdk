namespace Arcadia.ApiClient;

public sealed record ListUserEarnedBadges200Response
{
    [JsonPropertyName("data")]
    public required UserEarnedBadges Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
