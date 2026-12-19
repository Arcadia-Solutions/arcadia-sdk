namespace Arcadia.ApiClient;

public sealed record SetTorrentStaffChecked
{
    [JsonPropertyName("staff_checked")]
    public required bool StaffChecked { get; init; }

    [JsonPropertyName("torrent_id")]
    public required int TorrentId { get; init; }
}
