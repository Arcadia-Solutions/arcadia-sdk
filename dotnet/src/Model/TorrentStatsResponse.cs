namespace Arcadia.ApiClient;

public sealed record TorrentStatsResponse
{
    [JsonPropertyName("data")]
    public required List<TorrentStatsDataPoint> Data { get; init; }

    [JsonPropertyName("deletions")]
    public required List<TorrentDeletionsStatsDataPoint> Deletions { get; init; }

    [JsonPropertyName("title_groups_per_release_year")]
    public required List<TitleGroupsPerReleaseYearDataPoint> TitleGroupsPerReleaseYear { get; init; }

    /// <summary>site wide, regardless of the selected period</summary>
    [JsonPropertyName("total_seeding_size")]
    public required long TotalSeedingSize { get; init; }

    [JsonPropertyName("unique_uploaders")]
    public required long UniqueUploaders { get; init; }
}
