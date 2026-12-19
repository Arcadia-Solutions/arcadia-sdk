namespace Arcadia.ApiClient;

public sealed record EditedForumSubCategory
{
    [JsonPropertyName("allowed_user_ids")]
    public required List<int> AllowedUserIds { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("new_threads_restricted")]
    public required bool NewThreadsRestricted { get; init; }

    [JsonPropertyName("thread_sort_by")]
    public required ForumThreadSortBy ThreadSortBy { get; init; }

    [JsonPropertyName("thread_sort_direction")]
    public required ForumThreadSortDirection ThreadSortDirection { get; init; }

    [JsonPropertyName("minimum_user_class_name")]
    public string? MinimumUserClassName { get; init; }
}
