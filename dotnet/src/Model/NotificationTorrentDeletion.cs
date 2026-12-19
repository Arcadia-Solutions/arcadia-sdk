namespace Arcadia.ApiClient;

public sealed record NotificationTorrentDeletion
{
    [JsonPropertyName("deleted_at")]
    public required DateTimeOffset DeletedAt { get; init; }

    [JsonPropertyName("deletion_reason")]
    public required TorrentDeletionReason DeletionReason { get; init; }

    [JsonPropertyName("read_status")]
    public required bool ReadStatus { get; init; }

    [JsonPropertyName("title_group_name")]
    public required string TitleGroupName { get; init; }

    [JsonPropertyName("torrent_id")]
    public required int TorrentId { get; init; }

    [JsonPropertyName("extra_information")]
    public string? ExtraInformation { get; init; }

    [JsonPropertyName("replacement_torrent_id")]
    public int? ReplacementTorrentId { get; init; }
}
