namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<OAuthAuthorize200Response> OAuthAuthorizeAsync(OAuthAuthorize oAuthAuthorize, CancellationToken cancellationToken = default) =>
        SendJsonAsync<OAuthAuthorize200Response>(new("POST", "/api/auth/oauth-authorize")
        {
            Body = oAuthAuthorize,
        }, cancellationToken);
}
