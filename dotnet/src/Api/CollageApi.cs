namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditCollage200Response> CreateCollageAsync(UserCreatedCollage userCreatedCollage, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditCollage200Response>(new("POST", "/api/collages")
        {
            Body = userCreatedCollage,
        }, cancellationToken);

    public Task DeleteCollageAsync(long collageId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/collages")
        {
            Query =
            [
                ("collage_id", collageId),
            ],
        }, cancellationToken);

    public Task DeleteCollageEntryAsync(long collageId, int titleGroupId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/collages/entries")
        {
            Query =
            [
                ("collage_id", collageId),
                ("title_group_id", titleGroupId),
            ],
        }, cancellationToken);

    public Task<EditCollage200Response> EditCollageAsync(EditedCollage editedCollage, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditCollage200Response>(new("PUT", "/api/collages")
        {
            Body = editedCollage,
        }, cancellationToken);

    public Task<GetCollage200Response> GetCollageAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetCollage200Response>(new("GET", "/api/collages")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    /// <summary>Returns the collages the entries were added to</summary>
    public Task<InsertsEntriesIntoACollage201Response> InsertsEntriesIntoACollageAsync(List<UserCreatedCollageEntry> userCreatedCollageEntry, CancellationToken cancellationToken = default) =>
        SendJsonAsync<InsertsEntriesIntoACollage201Response>(new("POST", "/api/collages/entries")
        {
            Body = userCreatedCollageEntry,
        }, cancellationToken);
}
