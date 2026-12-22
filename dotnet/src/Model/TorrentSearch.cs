namespace Arcadia.ApiClient;

public sealed record TorrentSearch
{
    [JsonPropertyName("order_by_column")]
    public required TorrentSearchOrderByColumn OrderByColumn { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public required long Page { get; init; }

    [JsonPropertyName("page_size")]
    public required long PageSize { get; init; }

    [JsonPropertyName("title_group_include_empty_groups")]
    public required bool TitleGroupIncludeEmptyGroups { get; init; }

    [JsonPropertyName("artist_id")]
    public long? ArtistId { get; init; }

    [JsonPropertyName("collage_id")]
    public int? CollageId { get; init; }

    [JsonPropertyName("edition_group_book_format")]
    public List<BookFormat>? EditionGroupBookFormat { get; init; }

    /// <summary>hyphens and spaces are ignored</summary>
    [JsonPropertyName("edition_group_isbn_13")]
    public string? EditionGroupIsbn13 { get; init; }

    [JsonPropertyName("edition_group_name")]
    public string? EditionGroupName { get; init; }

    [JsonPropertyName("edition_group_source")]
    public List<Source>? EditionGroupSource { get; init; }

    /// <summary>the domain of the website whose ratings are sorted by with `title_group_public_rating` or `title_group_public_rating_votes`, ignored otherwise</summary>
    [JsonPropertyName("order_by_public_rating_domain")]
    public string? OrderByPublicRatingDomain { get; init; }

    [JsonPropertyName("series_id")]
    public long? SeriesId { get; init; }

    [JsonPropertyName("title_group_category")]
    public List<TitleGroupCategory>? TitleGroupCategory { get; init; }

    [JsonPropertyName("title_group_content_type")]
    public List<ContentType>? TitleGroupContentType { get; init; }

    [JsonPropertyName("title_group_name")]
    public string? TitleGroupName { get; init; }

    [JsonPropertyName("title_group_tags")]
    public string? TitleGroupTags { get; init; }

    [JsonPropertyName("torrent_created_by_id")]
    public int? TorrentCreatedById { get; init; }

    /// <summary>resolved into `torrent_created_by_id` by the search handler</summary>
    [JsonPropertyName("torrent_created_by_username")]
    public string? TorrentCreatedByUsername { get; init; }

    /// <summary>only the torrents this user has a confirmed hit and run on</summary>
    [JsonPropertyName("torrent_hit_and_run_by_id")]
    public int? TorrentHitAndRunById { get; init; }

    [JsonPropertyName("torrent_language")]
    public List<Language>? TorrentLanguage { get; init; }

    [JsonPropertyName("torrent_reported")]
    public bool? TorrentReported { get; init; }

    [JsonPropertyName("torrent_snatched_by_id")]
    public int? TorrentSnatchedById { get; init; }

    /// <summary>resolved into `torrent_snatched_by_id` by the search handler</summary>
    [JsonPropertyName("torrent_snatched_by_username")]
    public string? TorrentSnatchedByUsername { get; init; }

    [JsonPropertyName("torrent_staff_checked")]
    public bool? TorrentStaffChecked { get; init; }

    [JsonPropertyName("torrent_trumpable")]
    public bool? TorrentTrumpable { get; init; }

    [JsonPropertyName("torrent_video_resolution")]
    public List<VideoResolution>? TorrentVideoResolution { get; init; }

    [JsonPropertyName("user_id_bookmarks")]
    public long? UserIdBookmarks { get; init; }
}
