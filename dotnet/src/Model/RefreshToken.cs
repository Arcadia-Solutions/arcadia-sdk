namespace Arcadia.ApiClient;

public sealed record RefreshToken
{
    [JsonPropertyName("refresh_token")]
    public required string VarRefreshToken { get; init; }
}
