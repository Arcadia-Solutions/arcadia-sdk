namespace Arcadia.ApiClient;

public sealed record UploadInformation
{
    [JsonPropertyName("allow_uploader_set_torrent_bonus_points_cost")]
    public required bool AllowUploaderSetTorrentBonusPointsCost { get; init; }

    [JsonPropertyName("announce_url")]
    public required string AnnounceUrl { get; init; }

    [JsonPropertyName("bonus_points_given_on_upload")]
    public required long BonusPointsGivenOnUpload { get; init; }

    [JsonPropertyName("default_torrent_bonus_points_cost")]
    public required long DefaultTorrentBonusPointsCost { get; init; }

    /// <summary>External sources available on this instance, built in ones and the ones provided by plugins.</summary>
    [JsonPropertyName("external_sources")]
    public required List<ExternalSource> ExternalSources { get; init; }

    [JsonPropertyName("upload_page_top_text")]
    public string? UploadPageTopText { get; init; }
}
