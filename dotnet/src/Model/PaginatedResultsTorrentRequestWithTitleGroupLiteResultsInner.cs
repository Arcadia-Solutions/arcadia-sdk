namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTorrentRequestWithTitleGroupLiteResultsInner
{
    [JsonPropertyName("affiliated_artists")]
    public required List<AffiliatedArtistLite> AffiliatedArtists { get; init; }

    [JsonPropertyName("title_group")]
    public required TitleGroupLite TitleGroup { get; init; }

    [JsonPropertyName("torrent_request")]
    public required TorrentRequestHierarchyLite TorrentRequest { get; init; }

    [JsonPropertyName("series")]
    public SeriesLite? Series { get; init; }

    /// <summary>when the user subscribed to the request's comments, only set when listing their subscriptions</summary>
    [JsonPropertyName("subscribed_at")]
    public DateTimeOffset? SubscribedAt { get; init; }
}
