namespace Arcadia.ApiClient;

public sealed record SiteHighlight
{
    [JsonPropertyName("alias")]
    public required string Alias { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("enabled")]
    public required bool Enabled { get; init; }

    [JsonPropertyName("forum_thread_id")]
    public required long ForumThreadId { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("item_id")]
    public required long ItemId { get; init; }

    [JsonPropertyName("item_type")]
    public required SiteHighlightItemType ItemType { get; init; }

    [JsonPropertyName("position")]
    public required int Position { get; init; }
}
