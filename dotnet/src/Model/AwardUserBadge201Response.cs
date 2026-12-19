namespace Arcadia.ApiClient;

public sealed record AwardUserBadge201Response
{
    [JsonPropertyName("data")]
    public required UserEarnedBadge Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
