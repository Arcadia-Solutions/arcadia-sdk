namespace Arcadia.ApiClient;

public sealed record ForumSubCategoryHierarchy
{
    [JsonPropertyName("category")]
    public required ForumCategoryLite Category { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("is_allowed_poster")]
    public required bool IsAllowedPoster { get; init; }

    [JsonPropertyName("is_subscribed")]
    public required bool IsSubscribed { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("new_threads_restricted")]
    public required bool NewThreadsRestricted { get; init; }

    [JsonPropertyName("posts_amount")]
    public required long PostsAmount { get; init; }

    [JsonPropertyName("thread_sort_by")]
    public required ForumThreadSortBy ThreadSortBy { get; init; }

    [JsonPropertyName("thread_sort_direction")]
    public required ForumThreadSortDirection ThreadSortDirection { get; init; }

    [JsonPropertyName("threads_amount")]
    public required long ThreadsAmount { get; init; }

    /// <summary>only filled for users who can edit the sub category</summary>
    [JsonPropertyName("allowed_users")]
    public List<UserLite>? AllowedUsers { get; init; }

    [JsonPropertyName("latest_post_in_thread")]
    public ForumThreadPostLite? LatestPostInThread { get; init; }

    [JsonPropertyName("minimum_user_class_name")]
    public string? MinimumUserClassName { get; init; }

    [JsonPropertyName("threads")]
    public List<ForumThreadHierarchy>? Threads { get; init; }
}
