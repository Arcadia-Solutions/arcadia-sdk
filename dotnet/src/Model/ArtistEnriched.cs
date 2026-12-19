namespace Arcadia.ApiClient;

public sealed record ArtistEnriched
{
    [JsonPropertyName("artist")]
    public required Artist Artist { get; init; }

    [JsonPropertyName("is_subscribed_to_title_groups")]
    public required bool IsSubscribedToTitleGroups { get; init; }

    [JsonPropertyName("related_threads")]
    public required List<RelatedForumThread> RelatedThreads { get; init; }

    [JsonPropertyName("tags")]
    public required Dictionary<string, long> Tags { get; init; }

    [JsonPropertyName("title_group_stats")]
    public required TitleGroupStatsResponse TitleGroupStats { get; init; }
}
