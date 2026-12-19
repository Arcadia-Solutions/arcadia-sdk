namespace Arcadia.ApiClient;

public sealed record ForumThreadHierarchy
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLite CreatedBy { get; init; }

    [JsonPropertyName("ever_opened")]
    public required bool EverOpened { get; init; }

    [JsonPropertyName("has_new_posts")]
    public required bool HasNewPosts { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("latest_post")]
    public required ForumThreadPostLite LatestPost { get; init; }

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
