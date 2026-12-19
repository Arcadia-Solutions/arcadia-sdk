namespace Arcadia.ApiClient;

public sealed record MarkTorrentDeletionsAsReadForm
{
    [JsonPropertyName("torrent_ids")]
    public required List<int> TorrentIds { get; init; }
}
