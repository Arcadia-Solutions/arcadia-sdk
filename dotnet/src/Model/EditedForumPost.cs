namespace Arcadia.ApiClient;

public sealed record EditedForumPost
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("locked")]
    public required bool Locked { get; init; }

    [JsonPropertyName("sticky")]
    public required bool Sticky { get; init; }
}
