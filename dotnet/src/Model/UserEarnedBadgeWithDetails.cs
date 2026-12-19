namespace Arcadia.ApiClient;

public sealed record UserEarnedBadgeWithDetails
{
    [JsonPropertyName("awarded_at")]
    public required DateTimeOffset AwardedAt { get; init; }

    [JsonPropertyName("badge_category_id")]
    public required int BadgeCategoryId { get; init; }

    [JsonPropertyName("badge_description")]
    public required string BadgeDescription { get; init; }

    [JsonPropertyName("badge_id")]
    public required int BadgeId { get; init; }

    [JsonPropertyName("badge_image_url")]
    public required string BadgeImageUrl { get; init; }

    [JsonPropertyName("badge_is_secret")]
    public required bool BadgeIsSecret { get; init; }

    [JsonPropertyName("badge_name")]
    public required string BadgeName { get; init; }

    [JsonPropertyName("badge_type")]
    public required UserBadgeType BadgeType { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }

    [JsonPropertyName("awarded_by_id")]
    public int? AwardedById { get; init; }

    [JsonPropertyName("note")]
    public string? Note { get; init; }
}
