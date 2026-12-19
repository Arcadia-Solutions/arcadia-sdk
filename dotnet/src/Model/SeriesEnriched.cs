namespace Arcadia.ApiClient;

public sealed record SeriesEnriched
{
    [JsonPropertyName("related_threads")]
    public required List<RelatedForumThread> RelatedThreads { get; init; }

    [JsonPropertyName("series")]
    public required Series Series { get; init; }

    [JsonPropertyName("title_group_stats")]
    public required TitleGroupStatsResponse TitleGroupStats { get; init; }
}
