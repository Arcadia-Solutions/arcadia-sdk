namespace Arcadia.ApiClient;

public sealed record ForumSubCategoryAllowedPoster
{
    [JsonPropertyName("forum_sub_category_id")]
    public required int ForumSubCategoryId { get; init; }

    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }
}
