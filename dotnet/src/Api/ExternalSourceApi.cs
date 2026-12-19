namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    /// <summary>Gets the data of a resource from an external source, be it one bundled with arcadia or one provided by a plugin declared by the instance administrator.</summary>
    public Task<GetExternalSourceData200Response> GetExternalSourceDataAsync(string sourceId, string url, ContentType? contentType = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetExternalSourceData200Response>(new("GET", "/api/external-sources/{source_id}")
        {
            PathParameters = [("source_id", sourceId)],
            Query =
            [
                ("url", url),
                ("content_type", contentType),
            ],
        }, cancellationToken);
}
