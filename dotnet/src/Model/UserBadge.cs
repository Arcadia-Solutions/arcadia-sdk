namespace Arcadia.ApiClient;

public sealed record UserBadge
{
    [JsonPropertyName("badge_type")]
    public required UserBadgeType BadgeType { get; init; }

    [JsonPropertyName("category_id")]
    public required int CategoryId { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("image_url")]
    public required string ImageUrl { get; init; }

    [JsonPropertyName("is_secret")]
    public required bool IsSecret { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("revoke_when_criteria_unmet")]
    public required bool RevokeWhenCriteriaUnmet { get; init; }

    [JsonPropertyName("sort_order")]
    public required int SortOrder { get; init; }

    [JsonPropertyName("criteria")]
    public UserBadgeCriteria? Criteria { get; init; }
}
