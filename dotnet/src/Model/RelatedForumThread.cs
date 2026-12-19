namespace Arcadia.ApiClient;

public sealed record RelatedForumThread
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("forum_thread_id")]
    public required long ForumThreadId { get; init; }

    [JsonPropertyName("thread_name")]
    public required string ThreadName { get; init; }
}
