namespace Arcadia.ApiClient;

public sealed record ReorderForumSubCategories
{
    [JsonPropertyName("forum_category_id")]
    public required int ForumCategoryId { get; init; }

    [JsonPropertyName("sub_categories")]
    public required List<ReorderForumSubCategoryEntry> SubCategories { get; init; }
}
