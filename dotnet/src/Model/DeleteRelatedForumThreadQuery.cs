namespace Arcadia.ApiClient;

public sealed record DeleteRelatedForumThreadQuery
{
    [JsonPropertyName("forum_thread_id")]
    public required long ForumThreadId { get; init; }

    [JsonPropertyName("item_id")]
    public required long ItemId { get; init; }

    [JsonPropertyName("item_type")]
    public required SiteHighlightItemType ItemType { get; init; }
}
