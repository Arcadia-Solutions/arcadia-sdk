namespace Arcadia.ApiClient;

public sealed record IrcAuthResponse
{
    [JsonPropertyName("success")]
    public required bool Success { get; init; }
}
