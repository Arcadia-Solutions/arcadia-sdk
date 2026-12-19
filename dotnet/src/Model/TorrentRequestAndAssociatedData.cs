namespace Arcadia.ApiClient;

public sealed record TorrentRequestAndAssociatedData
{
    [JsonPropertyName("affiliated_artists")]
    public required List<AffiliatedArtistHierarchy> AffiliatedArtists { get; init; }

    [JsonPropertyName("comments")]
    public required List<TorrentRequestCommentHierarchy> Comments { get; init; }

    [JsonPropertyName("is_subscribed_to_comments")]
    public required bool IsSubscribedToComments { get; init; }

    [JsonPropertyName("series")]
    public required SeriesLite Series { get; init; }

    [JsonPropertyName("title_group")]
    public required TitleGroup TitleGroup { get; init; }

    [JsonPropertyName("torrent_request")]
    public required TorrentRequest TorrentRequest { get; init; }

    /// <summary>Only returned to users with the manage_unfilled_requests permission</summary>
    [JsonPropertyName("unfills")]
    public required List<TorrentRequestUnfillHierarchy> Unfills { get; init; }

    [JsonPropertyName("votes")]
    public required List<TorrentRequestVoteHierarchy> Votes { get; init; }

    [JsonPropertyName("filled_by_user")]
    public UserLite? FilledByUser { get; init; }
}
