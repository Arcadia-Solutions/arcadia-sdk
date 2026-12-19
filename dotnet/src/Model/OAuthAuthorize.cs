namespace Arcadia.ApiClient;

public sealed record OAuthAuthorize
{
    /// <summary>Query string of the authorization request, as the frontend authorize page received it.</summary>
    [JsonPropertyName("authorization_query")]
    public required string AuthorizationQuery { get; init; }
}
