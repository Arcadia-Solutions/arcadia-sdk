namespace Arcadia.ApiClient;

public sealed record PinForumThread
{
    [JsonPropertyName("pin")]
    public required bool Pin { get; init; }

    [JsonPropertyName("thread_id")]
    public required long ThreadId { get; init; }
}
