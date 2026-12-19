namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateSiteHighlight200Response> CreateSiteHighlightAsync(CreateSiteHighlight createSiteHighlight, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateSiteHighlight200Response>(new("POST", "/api/site-highlights")
        {
            Body = createSiteHighlight,
        }, cancellationToken);

    public Task DeleteSiteHighlightAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/site-highlights/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<CreateSiteHighlight200Response> EditSiteHighlightAsync(int id, EditSiteHighlight editSiteHighlight, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateSiteHighlight200Response>(new("PUT", "/api/site-highlights/{id}")
        {
            PathParameters = [("id", id)],
            Body = editSiteHighlight,
        }, cancellationToken);

    public Task<ListSiteHighlights200Response> ListSiteHighlightsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<ListSiteHighlights200Response>(new("GET", "/api/site-highlights"), cancellationToken);
}
