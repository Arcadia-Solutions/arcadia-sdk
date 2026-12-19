namespace Arcadia.ApiClient;

public sealed record PaginatedResultsCollageSubscriptionResultsInner
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("subscribed_at")]
    public required DateTimeOffset SubscribedAt { get; init; }

    [JsonPropertyName("cover")]
    public string? Cover { get; init; }
}
