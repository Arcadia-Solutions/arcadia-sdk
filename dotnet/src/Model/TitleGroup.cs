namespace Arcadia.ApiClient;

public sealed record TitleGroup
{
    [JsonPropertyName("content_type")]
    public required ContentType ContentType { get; init; }

    [JsonPropertyName("covers")]
    public required List<string> Covers { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("external_links")]
    public required List<string> ExternalLinks { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    /// <summary>the links of the master group, shared with its other title groups</summary>
    [JsonPropertyName("master_group_external_links")]
    public required List<string> MasterGroupExternalLinks { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("name_aliases")]
    public required List<string> NameAliases { get; init; }

    [JsonPropertyName("original_release_date_only_year_known")]
    public required bool OriginalReleaseDateOnlyYearKnown { get; init; }

    /// <summary>the collected ratings of the title group on external websites</summary>
    [JsonPropertyName("public_ratings")]
    public required List<PublicRating> PublicRatings { get; init; }

    [JsonPropertyName("screenshots")]
    public required List<string> Screenshots { get; init; }

    [JsonPropertyName("tags")]
    public required List<string> Tags { get; init; }

    [JsonPropertyName("trailers")]
    public required List<string> Trailers { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("user_rating_count")]
    public required int UserRatingCount { get; init; }

    [JsonPropertyName("category")]
    public TitleGroupCategory? Category { get; init; }

    [JsonPropertyName("country_from")]
    public string? CountryFrom { get; init; }

    [JsonPropertyName("master_group_id")]
    public int? MasterGroupId { get; init; }

    [JsonPropertyName("original_language")]
    public Language? OriginalLanguage { get; init; }

    [JsonPropertyName("original_release_date")]
    public required DateOnly? OriginalReleaseDate { get; init; }

    [JsonPropertyName("platform")]
    public Platform? Platform { get; init; }

    [JsonPropertyName("series_id")]
    public long? SeriesId { get; init; }

    [JsonPropertyName("tagline")]
    public string? Tagline { get; init; }

    /// <summary>mean of the ratings of the title group, None when there is none</summary>
    [JsonPropertyName("user_rating_average")]
    public float? UserRatingAverage { get; init; }
}
