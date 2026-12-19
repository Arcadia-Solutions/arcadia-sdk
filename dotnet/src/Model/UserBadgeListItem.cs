namespace Arcadia.ApiClient;

public sealed record UserBadgeListItem
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("is_secret")]
    public required bool IsSecret { get; init; }

    [JsonPropertyName("badge_type")]
    public UserBadgeType? BadgeType { get; init; }

    [JsonPropertyName("category_id")]
    public int? CategoryId { get; init; }

    [JsonPropertyName("created_at")]
    public DateTimeOffset? CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public int? CreatedById { get; init; }

    [JsonPropertyName("criteria")]
    public UserBadgeCriteria? Criteria { get; init; }

    [JsonPropertyName("description")]
    public string? Description { get; init; }

    [JsonPropertyName("image_url")]
    public string? ImageUrl { get; init; }

    [JsonPropertyName("name")]
    public string? Name { get; init; }

    [JsonPropertyName("revoke_when_criteria_unmet")]
    public bool? RevokeWhenCriteriaUnmet { get; init; }

    [JsonPropertyName("sort_order")]
    public int? SortOrder { get; init; }
}
