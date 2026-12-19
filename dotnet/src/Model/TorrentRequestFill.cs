namespace Arcadia.ApiClient;

public sealed record TorrentRequestFill
{
    [JsonPropertyName("torrent_id")]
    public required int TorrentId { get; init; }

    [JsonPropertyName("torrent_request_id")]
    public required long TorrentRequestId { get; init; }
}
