namespace Arcadia.ApiClient;

public sealed record ForumSubCategory
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("forum_category_id")]
    public required int ForumCategoryId { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("new_threads_restricted")]
    public required bool NewThreadsRestricted { get; init; }

    [JsonPropertyName("posts_amount")]
    public required long PostsAmount { get; init; }

    [JsonPropertyName("sort_order")]
    public required int SortOrder { get; init; }

    [JsonPropertyName("thread_sort_by")]
    public required ForumThreadSortBy ThreadSortBy { get; init; }

    [JsonPropertyName("thread_sort_direction")]
    public required ForumThreadSortDirection ThreadSortDirection { get; init; }

    [JsonPropertyName("threads_amount")]
    public required long ThreadsAmount { get; init; }

    /// <summary>only users of this class or of a class promoted from it see the sub category, every class when null</summary>
    [JsonPropertyName("minimum_user_class_name")]
    public string? MinimumUserClassName { get; init; }
}
