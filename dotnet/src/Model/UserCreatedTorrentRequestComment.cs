namespace Arcadia.ApiClient;

public sealed record UserCreatedTorrentRequestComment
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("torrent_request_id")]
    public required long TorrentRequestId { get; init; }
}
