namespace Arcadia.ApiClient;

public sealed record ForumThread
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("forum_sub_category_id")]
    public required int ForumSubCategoryId { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    /// <summary>only stops new replies in the thread, its author can still edit it</summary>
    [JsonPropertyName("locked")]
    public required bool Locked { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("pinned")]
    public required bool Pinned { get; init; }

    [JsonPropertyName("posts_amount")]
    public required long PostsAmount { get; init; }

    [JsonPropertyName("views_count")]
    public required long ViewsCount { get; init; }
}
