namespace Arcadia.ApiClient;

public sealed record UserCreatedTitleGroup
{
    [JsonPropertyName("affiliated_artists")]
    public required List<UserCreatedAffiliatedArtist> AffiliatedArtists { get; init; }

    [JsonPropertyName("content_type")]
    public required ContentType ContentType { get; init; }

    [JsonPropertyName("covers")]
    public required List<string> Covers { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("external_links")]
    public required List<string> ExternalLinks { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("name_aliases")]
    public required List<string> NameAliases { get; init; }

    [JsonPropertyName("original_release_date_only_year_known")]
    public required bool OriginalReleaseDateOnlyYearKnown { get; init; }

    [JsonPropertyName("screenshots")]
    public required List<string> Screenshots { get; init; }

    [JsonPropertyName("tags")]
    public required List<string> Tags { get; init; }

    [JsonPropertyName("trailers")]
    public required List<string> Trailers { get; init; }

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
}
