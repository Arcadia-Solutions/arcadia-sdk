namespace Arcadia.ApiClient;

/// <summary>An OAuth2 error answer, shaped as `{error}`.</summary>
public sealed record OAuthErrorResponse
{
    [JsonPropertyName("error")]
    public required string Error { get; init; }
}
