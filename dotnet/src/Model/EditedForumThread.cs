namespace Arcadia.ApiClient;

public sealed record EditedForumThread
{
    [JsonPropertyName("forum_sub_category_id")]
    public required int ForumSubCategoryId { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("locked")]
    public required bool Locked { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }
}
