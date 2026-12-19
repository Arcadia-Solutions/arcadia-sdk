namespace Arcadia.ApiClient;

public sealed record UserCreatedTorrentReport
{
    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("reported_torrent_id")]
    public required int ReportedTorrentId { get; init; }
}
