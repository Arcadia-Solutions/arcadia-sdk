namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    /// <summary>Checks and stores the registration ips that were never checked</summary>
    public Task<CheckMissingRegistrationIps200Response> CheckMissingRegistrationIpsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<CheckMissingRegistrationIps200Response>(new("POST", "/api/maintenance-tools/check-missing-registration-ips"), cancellationToken);

    /// <summary>Deletes the title groups without any undeleted torrent nor torrent request</summary>
    public Task<DeleteEmptyTitleGroups200Response> DeleteEmptyTitleGroupsAsync(DeleteEmptyTitleGroupsRequest deleteEmptyTitleGroupsRequest, CancellationToken cancellationToken = default) =>
        SendJsonAsync<DeleteEmptyTitleGroups200Response>(new("POST", "/api/maintenance-tools/delete-empty-title-groups")
        {
            Body = deleteEmptyTitleGroupsRequest,
        }, cancellationToken);

    /// <summary>Creates the missing ratings of every title group's external links, they are fetched in the background</summary>
    public Task<FetchMissingPublicRatings200Response> FetchMissingPublicRatingsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<FetchMissingPublicRatings200Response>(new("POST", "/api/maintenance-tools/fetch-missing-public-ratings"), cancellationToken);

    /// <summary>The title groups without any undeleted torrent nor torrent request</summary>
    public Task<GetEmptyTitleGroups200Response> GetEmptyTitleGroupsAsync(DateTimeOffset? createdAfter = null, DateTimeOffset? createdBefore = null, bool? countOnly = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetEmptyTitleGroups200Response>(new("GET", "/api/maintenance-tools/empty-title-groups")
        {
            Query =
            [
                ("created_after", createdAfter),
                ("created_before", createdBefore),
                ("count_only", countOnly),
            ],
        }, cancellationToken);

    public Task RecomputeCachedAmountsAsync(CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/maintenance-tools/recompute-cached-amounts"), cancellationToken);

    public Task<RehashTorrentsWithSourceTag200Response> RehashTorrentsWithSourceTagAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<RehashTorrentsWithSourceTag200Response>(new("POST", "/api/maintenance-tools/rehash-torrents"), cancellationToken);
}
