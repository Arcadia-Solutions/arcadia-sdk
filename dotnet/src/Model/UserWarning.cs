namespace Arcadia.ApiClient;

public sealed record UserWarning
{
    [JsonPropertyName("ban")]
    public required bool Ban { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("reason")]
    public required string Reason { get; init; }

    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }

    [JsonPropertyName("expires_at")]
    public DateTimeOffset? ExpiresAt { get; init; }

    [JsonPropertyName("removed_at")]
    public DateTimeOffset? RemovedAt { get; init; }

    [JsonPropertyName("removed_by_id")]
    public int? RemovedById { get; init; }
}
