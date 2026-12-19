namespace Arcadia.ApiClient;

public sealed record UserCreatedForumPost
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("forum_thread_id")]
    public required long ForumThreadId { get; init; }
}
