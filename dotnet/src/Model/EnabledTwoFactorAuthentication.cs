namespace Arcadia.ApiClient;

public sealed record EnabledTwoFactorAuthentication
{
    /// <summary>single use codes replacing the TOTP app when it is lost, only shown once</summary>
    [JsonPropertyName("recovery_codes")]
    public required List<string> RecoveryCodes { get; init; }

    /// <summary>tokens keeping the current session open, as every other session is closed</summary>
    [JsonPropertyName("tokens")]
    public required LoginResponse Tokens { get; init; }
}
