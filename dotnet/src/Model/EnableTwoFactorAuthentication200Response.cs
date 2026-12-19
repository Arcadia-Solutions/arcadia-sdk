namespace Arcadia.ApiClient;

public sealed record EnableTwoFactorAuthentication200Response
{
    [JsonPropertyName("data")]
    public required EnabledTwoFactorAuthentication Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
