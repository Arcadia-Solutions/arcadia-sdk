namespace Arcadia.ApiClient;

public sealed record ForumCategoryHierarchy
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("sub_categories")]
    public required List<ForumSubCategoryHierarchy> SubCategories { get; init; }

    [JsonPropertyName("minimum_user_class_name")]
    public string? MinimumUserClassName { get; init; }
}
