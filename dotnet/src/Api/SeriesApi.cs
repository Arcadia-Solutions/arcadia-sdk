namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<AddTitleGroupToSeries200Response> AddTitleGroupToSeriesAsync(AddTitleGroupToSeriesRequest addTitleGroupToSeriesRequest, CancellationToken cancellationToken = default) =>
        SendJsonAsync<AddTitleGroupToSeries200Response>(new("POST", "/api/series/title-group")
        {
            Body = addTitleGroupToSeriesRequest,
        }, cancellationToken);

    public Task<EditSeries200Response> CreateSeriesAsync(UserCreatedSeries userCreatedSeries, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditSeries200Response>(new("POST", "/api/series")
        {
            Body = userCreatedSeries,
        }, cancellationToken);

    public Task DeleteSeriesAsync(long id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/series")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task<EditSeries200Response> EditSeriesAsync(EditedSeries editedSeries, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditSeries200Response>(new("PUT", "/api/series")
        {
            Body = editedSeries,
        }, cancellationToken);

    public Task<GetSeries200Response> GetSeriesAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetSeries200Response>(new("GET", "/api/series")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task RemoveTitleGroupFromSeriesAsync(RemoveTitleGroupFromSeriesRequest removeTitleGroupFromSeriesRequest, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/series/title-group")
        {
            Body = removeTitleGroupFromSeriesRequest,
        }, cancellationToken);
}
