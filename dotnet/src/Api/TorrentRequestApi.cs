namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateTorrentRequest200Response> CreateTorrentRequestAsync(UserCreatedTorrentRequest userCreatedTorrentRequest, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateTorrentRequest200Response>(new("POST", "/api/torrent-requests")
        {
            Body = userCreatedTorrentRequest,
        }, cancellationToken);

    public Task<CreateTorrentRequestComment201Response> CreateTorrentRequestCommentAsync(UserCreatedTorrentRequestComment userCreatedTorrentRequestComment, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateTorrentRequestComment201Response>(new("POST", "/api/torrent-requests/comment")
        {
            Body = userCreatedTorrentRequestComment,
        }, cancellationToken);

    public Task<CreateTorrentRequestVote200Response> CreateTorrentRequestVoteAsync(UserCreatedTorrentRequestVote userCreatedTorrentRequestVote, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateTorrentRequestVote200Response>(new("POST", "/api/torrent-requests/vote")
        {
            Body = userCreatedTorrentRequestVote,
        }, cancellationToken);

    public Task DeleteTorrentRequestAsync(TorrentRequestToDelete torrentRequestToDelete, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/torrent-requests")
        {
            Body = torrentRequestToDelete,
        }, cancellationToken);

    public Task DeleteTorrentRequestCommentAsync(long id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/torrent-requests/comment/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<FillTorrentRequest200Response> FillTorrentRequestAsync(TorrentRequestFill torrentRequestFill, CancellationToken cancellationToken = default) =>
        SendJsonAsync<FillTorrentRequest200Response>(new("POST", "/api/torrent-requests/fill")
        {
            Body = torrentRequestFill,
        }, cancellationToken);

    public Task<GetTorrentRequest200Response> GetTorrentRequestAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTorrentRequest200Response>(new("GET", "/api/torrent-requests")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task UnfillTorrentRequestAsync(TorrentRequestUnfill torrentRequestUnfill, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/torrent-requests/unfill")
        {
            Body = torrentRequestUnfill,
        }, cancellationToken);
}
