namespace Arcadia.ApiClient;

/// <summary>Query of the paginated ratings of every title group, optionally only the ones written by `user_id`, filtered like [`TitleGroupRatingSearchQuery`] (no `content` matches every rating).</summary>
public sealed record SiteWideTitleGroupRatingSearchQuery
{
    [JsonPropertyName("maximum_rating")]
    public required int MaximumRating { get; init; }

    [JsonPropertyName("minimum_rating")]
    public required int MinimumRating { get; init; }

    [JsonPropertyName("order_by_column")]
    public required TitleGroupRatingSearchOrderByColumn OrderByColumn { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("content")]
    public string? Content { get; init; }

    [JsonPropertyName("user_id")]
    public int? UserId { get; init; }
}
