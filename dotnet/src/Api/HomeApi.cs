namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<GetHomeData200Response> GetHomeDataAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetHomeData200Response>(new("GET", "/api/home"), cancellationToken);
}
