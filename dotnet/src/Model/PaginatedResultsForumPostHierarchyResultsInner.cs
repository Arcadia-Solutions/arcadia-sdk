namespace Arcadia.ApiClient;

public sealed record PaginatedResultsForumPostHierarchyResultsInner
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
}
