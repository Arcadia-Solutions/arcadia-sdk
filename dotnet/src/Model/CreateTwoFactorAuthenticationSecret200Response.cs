namespace Arcadia.ApiClient;

public sealed record CreateTwoFactorAuthenticationSecret200Response
{
    [JsonPropertyName("data")]
    public required TwoFactorAuthenticationSecret Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
