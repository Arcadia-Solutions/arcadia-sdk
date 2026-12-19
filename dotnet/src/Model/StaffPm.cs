namespace Arcadia.ApiClient;

public sealed record StaffPm
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("resolved")]
    public required bool Resolved { get; init; }

    [JsonPropertyName("subject")]
    public required string Subject { get; init; }
}
