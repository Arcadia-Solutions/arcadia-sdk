namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<GetArcadiaSettings200Response> GetArcadiaSettingsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetArcadiaSettings200Response>(new("GET", "/api/arcadia-settings"), cancellationToken);

    public Task<GetPublicArcadiaSettings200Response> GetPublicArcadiaSettingsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetPublicArcadiaSettings200Response>(new("GET", "/api/arcadia-settings/public"), cancellationToken);

    public Task<GetArcadiaSettings200Response> UpdateArcadiaSettingsAsync(ArcadiaSettings arcadiaSettings, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetArcadiaSettings200Response>(new("PUT", "/api/arcadia-settings")
        {
            Body = arcadiaSettings,
        }, cancellationToken);
}
