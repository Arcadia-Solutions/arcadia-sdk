namespace Arcadia.ApiClient;

/// <summary>Aggregates over every title group of a single catalog, be it an artist, a series or a collage, without any period filter: unlike the torrent stats, these describe the catalog of that entry rather than its upload activity.</summary>
public sealed record TitleGroupStatsResponse
{
    [JsonPropertyName("content_types")]
    public required List<TitleGroupAttributeCountDataPoint> ContentTypes { get; init; }

    [JsonPropertyName("title_groups_per_release_year")]
    public required List<TitleGroupsPerReleaseYearDataPoint> TitleGroupsPerReleaseYear { get; init; }
}
