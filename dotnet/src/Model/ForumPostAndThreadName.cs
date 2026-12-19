namespace Arcadia.ApiClient;

public sealed record ForumPostAndThreadName
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("forum_thread_id")]
    public required long ForumThreadId { get; init; }

    [JsonPropertyName("forum_thread_name")]
    public required string ForumThreadName { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("sticky")]
    public required bool Sticky { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }
}
