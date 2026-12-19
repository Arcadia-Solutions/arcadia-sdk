namespace Arcadia.ApiClient;

public sealed record EnableTwoFactorAuthentication
{
    /// <summary>current code of the TOTP app, proving it was set up with the secret</summary>
    [JsonPropertyName("code")]
    public required string Code { get; init; }

    /// <summary>secret returned by the creation endpoint</summary>
    [JsonPropertyName("secret")]
    public required string Secret { get; init; }
}
