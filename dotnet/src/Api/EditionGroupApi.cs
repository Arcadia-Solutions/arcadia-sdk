namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditEditionGroup200Response> CreateEditionGroupAsync(UserCreatedEditionGroup userCreatedEditionGroup, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditEditionGroup200Response>(new("POST", "/api/edition-groups")
        {
            Body = userCreatedEditionGroup,
        }, cancellationToken);

    public Task DeleteEditionGroupAsync(int editionGroupId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/edition-groups")
        {
            Query =
            [
                ("edition_group_id", editionGroupId),
            ],
        }, cancellationToken);

    public Task<EditEditionGroup200Response> EditEditionGroupAsync(EditedEditionGroup editedEditionGroup, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditEditionGroup200Response>(new("PUT", "/api/edition-groups")
        {
            Body = editedEditionGroup,
        }, cancellationToken);
}
