namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<GetTitleGroupBookmark200Response> CreateTitleGroupBookmarkAsync(UserCreatedTitleGroupBookmark userCreatedTitleGroupBookmark, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTitleGroupBookmark200Response>(new("POST", "/api/title-group-bookmarks")
        {
            Body = userCreatedTitleGroupBookmark,
        }, cancellationToken);

    public Task<GetTitleGroupBookmark200Response> EditTitleGroupBookmarkAsync(EditedTitleGroupBookmark editedTitleGroupBookmark, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTitleGroupBookmark200Response>(new("PUT", "/api/title-group-bookmarks")
        {
            Body = editedTitleGroupBookmark,
        }, cancellationToken);

    public Task<GetTitleGroupBookmark200Response> GetTitleGroupBookmarkAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTitleGroupBookmark200Response>(new("GET", "/api/title-group-bookmarks")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task RemoveTitleGroupBookmarkAsync(long id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/title-group-bookmarks")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);
}
