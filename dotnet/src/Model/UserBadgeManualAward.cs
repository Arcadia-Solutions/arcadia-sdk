namespace Arcadia.ApiClient;

public sealed record UserBadgeManualAward
{
    [JsonPropertyName("badge_id")]
    public required int BadgeId { get; init; }

    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }

    [JsonPropertyName("note")]
    public string? Note { get; init; }
}
