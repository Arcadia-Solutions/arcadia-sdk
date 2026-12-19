namespace Arcadia.ApiClient;

public sealed record TorrentReport
{
    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("reported_at")]
    public required DateTimeOffset ReportedAt { get; init; }

    [JsonPropertyName("reported_by")]
    public required UserLite ReportedBy { get; init; }

    [JsonPropertyName("reported_torrent_id")]
    public required int ReportedTorrentId { get; init; }
}
