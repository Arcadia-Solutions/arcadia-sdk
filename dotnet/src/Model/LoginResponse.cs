namespace Arcadia.ApiClient;

public sealed record LoginResponse
{
    [JsonPropertyName("refresh_token")]
    public required string RefreshToken { get; init; }

    [JsonPropertyName("token")]
    public required string Token { get; init; }
}
