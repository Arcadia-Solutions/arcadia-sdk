namespace Arcadia.ApiClient;

public sealed record ResetPasskeyResponse
{
    [JsonPropertyName("passkey")]
    public required string Passkey { get; init; }
}
