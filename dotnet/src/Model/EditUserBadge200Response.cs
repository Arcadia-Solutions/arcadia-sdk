namespace Arcadia.ApiClient;

public sealed record EditUserBadge200Response
{
    [JsonPropertyName("data")]
    public required UserBadge Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
