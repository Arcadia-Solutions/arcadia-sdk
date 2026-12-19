namespace Arcadia.ApiClient;

public sealed record TorrentToDelete
{
    [JsonPropertyName("deletion_reason")]
    public required TorrentDeletionReason DeletionReason { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("extra_information")]
    public string? ExtraInformation { get; init; }

    [JsonPropertyName("replacement_torrent_id")]
    public int? ReplacementTorrentId { get; init; }
}
