namespace Arcadia.ApiClient;

public sealed record PaginatedResultsForumThreadSubscriptionResultsInner
{
    [JsonPropertyName("forum_sub_category_id")]
    public required int ForumSubCategoryId { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("subscribed_at")]
    public required DateTimeOffset SubscribedAt { get; init; }
}
