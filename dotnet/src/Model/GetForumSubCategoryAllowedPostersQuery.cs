namespace Arcadia.ApiClient;

public sealed record GetForumSubCategoryAllowedPostersQuery
{
    [JsonPropertyName("forum_sub_category_id")]
    public required int ForumSubCategoryId { get; init; }
}
