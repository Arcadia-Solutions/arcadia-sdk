namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditCSSSheet200Response> CreateCSSSheetAsync(UserCreatedCssSheet userCreatedCssSheet, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditCSSSheet200Response>(new("POST", "/api/css-sheets")
        {
            Body = userCreatedCssSheet,
        }, cancellationToken);

    public Task<EditCSSSheet200Response> EditCSSSheetAsync(EditedCssSheet editedCssSheet, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditCSSSheet200Response>(new("PUT", "/api/css-sheets")
        {
            Body = editedCssSheet,
        }, cancellationToken);

    public Task<EditCSSSheet200Response> GetCSSSheetAsync(string name, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditCSSSheet200Response>(new("GET", "/api/css-sheets/{name}")
        {
            PathParameters = [("name", name)],
        }, cancellationToken);

    public Task<HttpResponseMessage> GetCSSSheetContentAsync(string name, CancellationToken cancellationToken = default) =>
        SendAsync(new("GET", "/api/css/{name}.css")
        {
            PathParameters = [("name", name)],
        }, cancellationToken);

    public Task<GetCSSSheets200Response> GetCSSSheetsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetCSSSheets200Response>(new("GET", "/api/css-sheets"), cancellationToken);
}
