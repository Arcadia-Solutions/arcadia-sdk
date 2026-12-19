namespace Arcadia.ApiClient;

public sealed record UserEarnedBadge
{
    [JsonPropertyName("awarded_at")]
    public required DateTimeOffset AwardedAt { get; init; }

    [JsonPropertyName("badge_id")]
    public required int BadgeId { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }

    [JsonPropertyName("awarded_by_id")]
    public int? AwardedById { get; init; }

    [JsonPropertyName("note")]
    public string? Note { get; init; }
}
