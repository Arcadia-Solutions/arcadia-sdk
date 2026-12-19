namespace Arcadia.ApiClient;

public sealed record UserCreatedForumSubCategory
{
    [JsonPropertyName("allowed_user_ids")]
    public required List<int> AllowedUserIds { get; init; }

    [JsonPropertyName("forum_category_id")]
    public required int ForumCategoryId { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("new_threads_restricted")]
    public required bool NewThreadsRestricted { get; init; }

    [JsonPropertyName("minimum_user_class_name")]
    public string? MinimumUserClassName { get; init; }
}
