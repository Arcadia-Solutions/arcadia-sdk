namespace Arcadia.ApiClient;

public sealed record TwoFactorAuthenticationSecret
{
    /// <summary>otpauth URL of the secret, shown as a QR code for the TOTP apps to scan</summary>
    [JsonPropertyName("otpauth_url")]
    public required string OtpauthUrl { get; init; }

    /// <summary>base32 secret, for the TOTP apps that cannot scan the QR code</summary>
    [JsonPropertyName("secret")]
    public required string Secret { get; init; }
}
