namespace Arcadia.ApiClient;

public sealed record Torrent
{
    [JsonPropertyName("bonus_points_snatch_cost")]
    public required long BonusPointsSnatchCost { get; init; }

    [JsonPropertyName("container")]
    public required string Container { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("deleted_at")]
    public required DateTimeOffset DeletedAt { get; init; }

    [JsonPropertyName("download_factor")]
    public required int DownloadFactor { get; init; }

    [JsonPropertyName("edition_group_id")]
    public required int EditionGroupId { get; init; }

    [JsonPropertyName("extras")]
    public required List<Extras> Extras { get; init; }

    [JsonPropertyName("features")]
    public required List<Features> Features { get; init; }

    [JsonPropertyName("file_amount_per_type")]
    public required Dictionary<string, int> FileAmountPerType { get; init; }

    [JsonPropertyName("file_list")]
    public required TorrentFileList FileList { get; init; }

    [JsonPropertyName("grabbed")]
    public required long Grabbed { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("info_hash")]
    public required List<int> InfoHash { get; init; }

    [JsonPropertyName("leechers")]
    public required long Leechers { get; init; }

    [JsonPropertyName("logs")]
    public required List<string> Logs { get; init; }

    [JsonPropertyName("media")]
    public required TorrentMedia Media { get; init; }

    [JsonPropertyName("seeders")]
    public required long Seeders { get; init; }

    [JsonPropertyName("size")]
    public required long Size { get; init; }

    [JsonPropertyName("staff_checked")]
    public required bool StaffChecked { get; init; }

    [JsonPropertyName("times_completed")]
    public required int TimesCompleted { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("upload_factor")]
    public required int UploadFactor { get; init; }

    [JsonPropertyName("upload_method")]
    public required string UploadMethod { get; init; }

    [JsonPropertyName("uploaded_as_anonymous")]
    public required bool UploadedAsAnonymous { get; init; }

    [JsonPropertyName("deleted_by_id")]
    public long? DeletedById { get; init; }

    [JsonPropertyName("description")]
    public string? Description { get; init; }

    [JsonPropertyName("extra_text")]
    public string? ExtraText { get; init; }

    [JsonPropertyName("log_checksum")]
    public LogChecksum? LogChecksum { get; init; }

    [JsonPropertyName("log_deductions")]
    public List<LogDeduction>? LogDeductions { get; init; }

    [JsonPropertyName("log_score")]
    public int? LogScore { get; init; }

    [JsonPropertyName("mediainfo")]
    public string? Mediainfo { get; init; }

    [JsonPropertyName("release_group")]
    public string? ReleaseGroup { get; init; }

    [JsonPropertyName("release_name")]
    public string? ReleaseName { get; init; }

    [JsonPropertyName("trumpable")]
    public string? Trumpable { get; init; }
}
