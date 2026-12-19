namespace Arcadia.ApiClient;

public sealed record TorrentRequestHierarchyLite
{
    [JsonPropertyName("bounty")]
    public required TorrentRequestBounty Bounty { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLite CreatedBy { get; init; }

    [JsonPropertyName("torrent_request")]
    public required TorrentRequest TorrentRequest { get; init; }

    [JsonPropertyName("user_votes_amount")]
    public required int UserVotesAmount { get; init; }

    [JsonPropertyName("filled_by")]
    public UserLite? FilledBy { get; init; }
}
