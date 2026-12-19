namespace Arcadia.ApiClient;

public sealed record PaginatedResultsForumSubCategorySubscriptionResultsInner
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("subscribed_at")]
    public required DateTimeOffset SubscribedAt { get; init; }
}
