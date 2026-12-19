namespace Arcadia.ApiClient;

public sealed record ForumPoll
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("forum_thread_id")]
    public required long ForumThreadId { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("question")]
    public required string Question { get; init; }
}
