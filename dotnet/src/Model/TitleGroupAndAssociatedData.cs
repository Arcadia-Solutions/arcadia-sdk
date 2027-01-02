namespace Arcadia.ApiClient;

public sealed record TitleGroupAndAssociatedData
{
    [JsonPropertyName("affiliated_artists")]
    public required List<AffiliatedArtistHierarchy> AffiliatedArtists { get; init; }

    [JsonPropertyName("affiliated_entities")]
    public required List<AffiliatedEntityHierarchy> AffiliatedEntities { get; init; }

    [JsonPropertyName("collages")]
    public required List<TitleGroupCollage> Collages { get; init; }

    [JsonPropertyName("edition_groups")]
    public required List<EditionGroupHierarchy> EditionGroups { get; init; }

    [JsonPropertyName("in_same_master_group")]
    public required List<MasterGroupEntry> InSameMasterGroup { get; init; }

    [JsonPropertyName("is_subscribed_to_comments")]
    public required bool IsSubscribedToComments { get; init; }

    [JsonPropertyName("is_subscribed_to_torrents")]
    public required bool IsSubscribedToTorrents { get; init; }

    [JsonPropertyName("related_threads")]
    public required List<RelatedForumThread> RelatedThreads { get; init; }

    [JsonPropertyName("similar_title_groups")]
    public required List<SimilarTitleGroupLite> SimilarTitleGroups { get; init; }

    [JsonPropertyName("title_group")]
    public required TitleGroup TitleGroup { get; init; }

    [JsonPropertyName("title_group_comments")]
    public required List<TitleGroupCommentHierarchy> TitleGroupComments { get; init; }

    [JsonPropertyName("torrent_requests")]
    public required List<TorrentRequestHierarchyLite> TorrentRequests { get; init; }

    [JsonPropertyName("bookmark_id")]
    public long? BookmarkId { get; init; }

    [JsonPropertyName("master_group")]
    public MasterGroup? MasterGroup { get; init; }

    /// <summary>the requesting user's rating of this title group</summary>
    [JsonPropertyName("own_rating")]
    public TitleGroupRating? OwnRating { get; init; }

    [JsonPropertyName("series")]
    public SeriesLite? Series { get; init; }
}
