namespace Arcadia.ApiClient;

public sealed record PaginatedResultsBonusPointsLogResultsInner
{
    [JsonPropertyName("action")]
    public required BonusPointsLogAction Action { get; init; }

    [JsonPropertyName("amount")]
    public required long Amount { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }

    [JsonPropertyName("details")]
    public string? Details { get; init; }

    [JsonPropertyName("item_id")]
    public long? ItemId { get; init; }
}
