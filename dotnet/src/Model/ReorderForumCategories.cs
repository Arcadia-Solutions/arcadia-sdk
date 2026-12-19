namespace Arcadia.ApiClient;

public sealed record ReorderForumCategories
{
    [JsonPropertyName("categories")]
    public required List<ReorderForumCategoryEntry> Categories { get; init; }
}
