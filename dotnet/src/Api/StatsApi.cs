namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<GetForumStats200Response> GetForumStatsAsync(DateOnly from, DateOnly to, StatsInterval interval, ForumStatsGroupBy groupBy, ForumStatsMetric metric, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetForumStats200Response>(new("GET", "/api/stats/forum")
        {
            Query =
            [
                ("from", from),
                ("to", to),
                ("interval", interval),
                ("group_by", groupBy),
                ("metric", metric),
            ],
        }, cancellationToken);

    /// <summary>Only returns the deleted torrents and the title groups per release year when no grouping is selected</summary>
    public Task<GetTorrentStats200Response> GetTorrentStatsAsync(DateOnly from, DateOnly to, StatsInterval interval, TorrentStatsGroupBy groupBy, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTorrentStats200Response>(new("GET", "/api/stats/torrents")
        {
            Query =
            [
                ("from", from),
                ("to", to),
                ("interval", interval),
                ("group_by", groupBy),
            ],
        }, cancellationToken);

    public Task<GetUserStats200Response> GetUserStatsAsync(DateOnly from, DateOnly to, StatsInterval interval, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetUserStats200Response>(new("GET", "/api/stats/users")
        {
            Query =
            [
                ("from", from),
                ("to", to),
                ("interval", interval),
            ],
        }, cancellationToken);
}
