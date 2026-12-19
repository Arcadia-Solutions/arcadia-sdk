namespace Arcadia.ApiClient;

public sealed record ReorderForumCategoryEntry
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("sort_order")]
    public required int SortOrder { get; init; }
}
