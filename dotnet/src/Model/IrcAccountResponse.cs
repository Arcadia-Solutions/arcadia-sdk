namespace Arcadia.ApiClient;

public sealed record IrcAccountResponse
{
    [JsonPropertyName("irc_password")]
    public required string IrcPassword { get; init; }
}
