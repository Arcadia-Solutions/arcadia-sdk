namespace Arcadia.ApiClient;

public sealed record UserCreatedForumPoll
{
    [JsonPropertyName("forum_thread_id")]
    public required long ForumThreadId { get; init; }

    [JsonPropertyName("options")]
    public required List<string> Options { get; init; }

    [JsonPropertyName("question")]
    public required string Question { get; init; }
}
