namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTitleGroupSubscriptionResultsInner
{
    [JsonPropertyName("affiliated_artists")]
    public required List<AffiliatedArtistLite> AffiliatedArtists { get; init; }

    [JsonPropertyName("content_type")]
    public required ContentType ContentType { get; init; }

    [JsonPropertyName("covers")]
    public required List<string> Covers { get; init; }

    [JsonPropertyName("edition_groups")]
    public required List<EditionGroupHierarchyLite> EditionGroups { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("original_release_date_only_year_known")]
    public required bool OriginalReleaseDateOnlyYearKnown { get; init; }

    /// <summary>the collected ratings of the title group on external websites</summary>
    [JsonPropertyName("public_ratings")]
    public required List<PublicRating> PublicRatings { get; init; }

    [JsonPropertyName("tags")]
    public required List<string> Tags { get; init; }

    [JsonPropertyName("user_rating_count")]
    public required int UserRatingCount { get; init; }

    [JsonPropertyName("subscribed_at")]
    public required DateTimeOffset SubscribedAt { get; init; }

    [JsonPropertyName("category")]
    public TitleGroupCategory? Category { get; init; }

    [JsonPropertyName("original_release_date")]
    public required DateOnly? OriginalReleaseDate { get; init; }

    [JsonPropertyName("platform")]
    public Platform? Platform { get; init; }

    [JsonPropertyName("series")]
    public SeriesLite? Series { get; init; }

    [JsonPropertyName("user_rating_average")]
    public float? UserRatingAverage { get; init; }
}
