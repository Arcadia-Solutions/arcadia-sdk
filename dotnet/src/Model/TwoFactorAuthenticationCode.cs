namespace Arcadia.ApiClient;

public sealed record TwoFactorAuthenticationCode
{
    /// <summary>current code of the TOTP app, or one of the recovery codes</summary>
    [JsonPropertyName("code")]
    public required string Code { get; init; }

    [JsonPropertyName("is_recovery_code")]
    public required bool IsRecoveryCode { get; init; }
}
