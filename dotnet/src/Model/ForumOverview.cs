namespace Arcadia.ApiClient;

public sealed record ForumOverview
{
    [JsonPropertyName("forum_categories")]
    public required List<ForumCategoryHierarchy> ForumCategories { get; init; }

    [JsonPropertyName("latest_posts_in_threads")]
    public required List<ForumSearchResult> LatestPostsInThreads { get; init; }
}
