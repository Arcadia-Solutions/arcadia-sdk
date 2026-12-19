namespace Arcadia.ApiClient;

public sealed record DeleteTorrentReportQuery
{
    [JsonPropertyName("torrent_report_id")]
    public required long TorrentReportId { get; init; }
}
