namespace Arcadia.ApiClient;

public sealed record MoveTorrentToEditionGroup
{
    [JsonPropertyName("target_edition_group_id")]
    public required int TargetEditionGroupId { get; init; }

    [JsonPropertyName("torrent_id")]
    public required int TorrentId { get; init; }
}
