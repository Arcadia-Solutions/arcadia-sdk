namespace Arcadia.ApiClient;

public sealed record OAuthAuthorizeResponse
{
    /// <summary>Where to send the browser: the client's redirect URI with a code, or with an error.</summary>
    [JsonPropertyName("redirect_url")]
    public required string RedirectUrl { get; init; }
}
