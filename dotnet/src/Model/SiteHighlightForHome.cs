namespace Arcadia.ApiClient;

public sealed record SiteHighlightForHome
{
    [JsonPropertyName("alias")]
    public required string Alias { get; init; }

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

    [JsonPropertyName("item_image")]
    public string? ItemImage { get; init; }
}
