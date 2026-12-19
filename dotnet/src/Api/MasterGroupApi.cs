namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateMasterGroup200Response> CreateMasterGroupAsync(UserCreatedMasterGroup userCreatedMasterGroup, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateMasterGroup200Response>(new("POST", "/api/master-groups")
        {
            Body = userCreatedMasterGroup,
        }, cancellationToken);
}
