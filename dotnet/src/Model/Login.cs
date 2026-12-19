namespace Arcadia.ApiClient;

public sealed record Login
{
    [JsonPropertyName("password")]
    public required string Password { get; init; }

    [JsonPropertyName("remember_me")]
    public required bool RememberMe { get; init; }

    [JsonPropertyName("username")]
    public required string Username { get; init; }

    /// <summary>Required when the user enabled two factor authentication, ignored otherwise</summary>
    [JsonPropertyName("two_factor_authentication")]
    public TwoFactorAuthenticationCode? TwoFactorAuthentication { get; init; }
}
