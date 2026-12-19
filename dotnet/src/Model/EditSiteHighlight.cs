namespace Arcadia.ApiClient;

public sealed record EditSiteHighlight
{
    [JsonPropertyName("remove_previous_related_thread")]
    public required bool RemovePreviousRelatedThread { get; init; }

    [JsonPropertyName("alias")]
    public string? Alias { get; init; }

    [JsonPropertyName("enabled")]
    public bool? Enabled { get; init; }

    [JsonPropertyName("forum_thread_id")]
    public long? ForumThreadId { get; init; }

    [JsonPropertyName("item_id")]
    public long? ItemId { get; init; }

    [JsonPropertyName("item_type")]
    public SiteHighlightItemType? ItemType { get; init; }

    [JsonPropertyName("position")]
    public int? Position { get; init; }
}
