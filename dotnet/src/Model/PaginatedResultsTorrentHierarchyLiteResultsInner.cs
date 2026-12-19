namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTorrentHierarchyLiteResultsInner
{
    [JsonPropertyName("bonus_points_snatch_cost")]
    public required long BonusPointsSnatchCost { get; init; }

    [JsonPropertyName("container")]
    public required string Container { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("download_factor")]
    public required int DownloadFactor { get; init; }

    [JsonPropertyName("edition_group_id")]
    public required int EditionGroupId { get; init; }

    [JsonPropertyName("extras")]
    public required List<Extras> Extras { get; init; }

    [JsonPropertyName("features")]
    public required List<Features> Features { get; init; }

    [JsonPropertyName("grabbed")]
    public required long Grabbed { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("leechers")]
    public required long Leechers { get; init; }

    [JsonPropertyName("media")]
    public required TorrentMedia Media { get; init; }

    [JsonPropertyName("reports")]
    public required List<TorrentReport> Reports { get; init; }

    [JsonPropertyName("seeders")]
    public required long Seeders { get; init; }

    [JsonPropertyName("size")]
    public required long Size { get; init; }

    [JsonPropertyName("staff_checked")]
    public required bool StaffChecked { get; init; }

    [JsonPropertyName("times_completed")]
    public required int TimesCompleted { get; init; }

    [JsonPropertyName("upload_factor")]
    public required int UploadFactor { get; init; }

    [JsonPropertyName("upload_method")]
    public required string UploadMethod { get; init; }

    /// <summary>`created_by` is only filled for the uploader themselves and for the users allowed to see the information hidden by the paranoia settings, this tells them the upload is anonymous.</summary>
    [JsonPropertyName("uploaded_as_anonymous")]
    public required bool UploadedAsAnonymous { get; init; }

    [JsonPropertyName("created_by")]
    public UserLite? CreatedBy { get; init; }

    [JsonPropertyName("extra_text")]
    public string? ExtraText { get; init; }

    [JsonPropertyName("log_checksum")]
    public LogChecksum? LogChecksum { get; init; }

    [JsonPropertyName("log_score")]
    public int? LogScore { get; init; }

    [JsonPropertyName("peer_status")]
    public PeerStatus? PeerStatus { get; init; }

    [JsonPropertyName("release_group")]
    public string? ReleaseGroup { get; init; }

    [JsonPropertyName("release_name")]
    public string? ReleaseName { get; init; }

    [JsonPropertyName("trumpable")]
    public string? Trumpable { get; init; }
}
