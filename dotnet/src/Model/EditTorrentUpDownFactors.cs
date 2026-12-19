namespace Arcadia.ApiClient;

public sealed record EditTorrentUpDownFactors
{
    [JsonPropertyName("download_factor")]
    public required int DownloadFactor { get; init; }

    [JsonPropertyName("torrent_id")]
    public required int TorrentId { get; init; }

    [JsonPropertyName("upload_factor")]
    public required int UploadFactor { get; init; }
}
