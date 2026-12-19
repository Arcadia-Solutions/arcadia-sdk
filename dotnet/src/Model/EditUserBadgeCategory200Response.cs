namespace Arcadia.ApiClient;

public sealed record EditUserBadgeCategory200Response
{
    [JsonPropertyName("data")]
    public required UserBadgeCategory Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
