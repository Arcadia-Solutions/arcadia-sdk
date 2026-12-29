namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateMasterGroup201Response> CreateMasterGroupAsync(UserCreatedMasterGroup userCreatedMasterGroup, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateMasterGroup201Response>(new("POST", "/api/master-groups")
        {
            Body = userCreatedMasterGroup,
        }, cancellationToken);
}
