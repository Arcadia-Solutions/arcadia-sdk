namespace Arcadia.ApiClient;

public sealed record TorrentRequestToDelete
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }

    /// <summary>Only taken into account when the deletion is done with the delete_torrent_request permission</summary>
    [JsonPropertyName("refund_bounty")]
    public required bool RefundBounty { get; init; }

    /// <summary>Optional message sent to the voters, only taken into account when the deletion is done with the delete_torrent_request permission</summary>
    [JsonPropertyName("message")]
    public string? Message { get; init; }
}
