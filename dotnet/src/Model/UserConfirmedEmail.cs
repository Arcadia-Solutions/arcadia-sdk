namespace Arcadia.ApiClient;

public sealed record UserConfirmedEmail
{
    [JsonPropertyName("token")]
    public required string Token { get; init; }
}
