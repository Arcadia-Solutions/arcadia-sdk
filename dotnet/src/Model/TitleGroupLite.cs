namespace Arcadia.ApiClient;

public sealed record TitleGroupLite
{
    [JsonPropertyName("content_type")]
    public required ContentType ContentType { get; init; }

    [JsonPropertyName("covers")]
    public required List<string> Covers { get; init; }

    [JsonPropertyName("edition_groups")]
    public required List<EditionGroupInfoLite> EditionGroups { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("original_release_date_only_year_known")]
    public required bool OriginalReleaseDateOnlyYearKnown { get; init; }

    [JsonPropertyName("original_release_date")]
    public required DateOnly? OriginalReleaseDate { get; init; }

    [JsonPropertyName("platform")]
    public Platform? Platform { get; init; }

    [JsonPropertyName("series")]
    public SeriesLite? Series { get; init; }
}
