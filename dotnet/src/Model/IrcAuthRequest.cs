namespace Arcadia.ApiClient;

public sealed record IrcAuthRequest
{
    [JsonPropertyName("accountName")]
    public required string AccountName { get; init; }

    [JsonPropertyName("passphrase")]
    public required string Passphrase { get; init; }
}
