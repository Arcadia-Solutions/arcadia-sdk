namespace Arcadia.ApiClient;

public sealed record ForumStatsResponse
{
    [JsonPropertyName("average_post_length")]
    public required double AveragePostLength { get; init; }

    [JsonPropertyName("average_posts_per_thread")]
    public required double AveragePostsPerThread { get; init; }

    [JsonPropertyName("data")]
    public required List<ForumStatsDataPoint> Data { get; init; }

    [JsonPropertyName("total_content_length")]
    public required long TotalContentLength { get; init; }

    [JsonPropertyName("total_posts_created")]
    public required long TotalPostsCreated { get; init; }

    [JsonPropertyName("total_threads_created")]
    public required long TotalThreadsCreated { get; init; }

    [JsonPropertyName("unique_posters")]
    public required long UniquePosters { get; init; }

    [JsonPropertyName("unique_thread_creators")]
    public required long UniqueThreadCreators { get; init; }
}
