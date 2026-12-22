namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<GetNotificationCounts200Response> GetNotificationCountsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetNotificationCounts200Response>(new("GET", "/api/notifications/counts"), cancellationToken);

    public Task<GetNotifications200Response> GetNotificationsAsync(bool includeRead, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetNotifications200Response>(new("GET", "/api/notifications")
        {
            Query =
            [
                ("include_read", includeRead),
            ],
        }, cancellationToken);

    public Task MarkAllNotificationsAsReadAsync(NotificationKind kind, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/notifications/{kind}/read-all")
        {
            PathParameters = [("kind", kind)],
        }, cancellationToken);

    public Task MarkHitAndRunNotificationAsReadAsync(int torrentId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/notifications/hit-and-runs/{torrent_id}/read")
        {
            PathParameters = [("torrent_id", torrentId)],
        }, cancellationToken);

    public Task MarkReseedRequestNotificationsAsReadAsync(int torrentId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/notifications/reseed-requests/{torrent_id}/read")
        {
            PathParameters = [("torrent_id", torrentId)],
        }, cancellationToken);

    public Task MarkTorrentDeletionNotificationsAsReadAsync(MarkTorrentDeletionsAsReadForm markTorrentDeletionsAsReadForm, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/notifications/torrent-deletions/read")
        {
            Body = markTorrentDeletionsAsReadForm,
        }, cancellationToken);
}
