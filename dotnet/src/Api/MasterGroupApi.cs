namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditMasterGroup200Response> EditMasterGroupAsync(EditedMasterGroup editedMasterGroup, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditMasterGroup200Response>(new("PUT", "/api/master-groups")
        {
            Body = editedMasterGroup,
        }, cancellationToken);

    public Task LinkTitleGroupsInMasterGroupAsync(LinkTitleGroupsInMasterGroupRequest linkTitleGroupsInMasterGroupRequest, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/master-groups/title-group")
        {
            Body = linkTitleGroupsInMasterGroupRequest,
        }, cancellationToken);

    public Task RemoveTitleGroupFromMasterGroupAsync(RemoveTitleGroupFromMasterGroupRequest removeTitleGroupFromMasterGroupRequest, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/master-groups/title-group")
        {
            Body = removeTitleGroupFromMasterGroupRequest,
        }, cancellationToken);
}
