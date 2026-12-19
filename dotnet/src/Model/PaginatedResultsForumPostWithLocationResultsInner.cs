namespace Arcadia.ApiClient;

/// <summary>A forum post displayed outside of its thread: it carries the thread, sub category and category it was written in.</summary>
public sealed record PaginatedResultsForumPostWithLocationResultsInner
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLiteAvatar CreatedBy { get; init; }

    [JsonPropertyName("forum_thread_id")]
    public required long ForumThreadId { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("locked")]
    public required bool Locked { get; init; }

    /// <summary>Only filled when reading the posts of a thread; empty everywhere else.</summary>
    [JsonPropertyName("reactions")]
    public required List<ContentReaction> Reactions { get; init; }

    [JsonPropertyName("sticky")]
    public required bool Sticky { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("category_id")]
    public required int CategoryId { get; init; }

    [JsonPropertyName("category_name")]
    public required string CategoryName { get; init; }

    [JsonPropertyName("sub_category_id")]
    public required int SubCategoryId { get; init; }

    [JsonPropertyName("sub_category_name")]
    public required string SubCategoryName { get; init; }

    [JsonPropertyName("thread_name")]
    public required string ThreadName { get; init; }
}
