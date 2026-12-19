namespace Arcadia.ApiClient;

public sealed record DisableTwoFactorAuthentication
{
    [JsonPropertyName("password")]
    public required string Password { get; init; }

    [JsonPropertyName("two_factor_authentication")]
    public required TwoFactorAuthenticationCode TwoFactorAuthentication { get; init; }
}
