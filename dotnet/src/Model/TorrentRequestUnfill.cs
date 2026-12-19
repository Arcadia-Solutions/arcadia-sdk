namespace Arcadia.ApiClient;

public sealed record TorrentRequestUnfill
{
    [JsonPropertyName("reason")]
    public required string Reason { get; init; }

    [JsonPropertyName("torrent_request_id")]
    public required long TorrentRequestId { get; init; }
}
