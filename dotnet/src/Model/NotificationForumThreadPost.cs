namespace Arcadia.ApiClient;

public sealed record NotificationForumThreadPost
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("forum_post_id")]
    public required long ForumPostId { get; init; }

    [JsonPropertyName("forum_thread_id")]
    public required long ForumThreadId { get; init; }

    [JsonPropertyName("forum_thread_name")]
    public required string ForumThreadName { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("read_status")]
    public required bool ReadStatus { get; init; }
}
