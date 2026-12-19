namespace Arcadia.ApiClient;

public sealed record UserCreatedForumThread
{
    [JsonPropertyName("first_post")]
    public required UserCreatedForumPost FirstPost { get; init; }

    [JsonPropertyName("forum_sub_category_id")]
    public required int ForumSubCategoryId { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }
}
