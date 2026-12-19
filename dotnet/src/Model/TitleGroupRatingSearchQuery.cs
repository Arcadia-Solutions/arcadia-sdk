namespace Arcadia.ApiClient;

/// <summary>Query of the paginated ratings of a title group whose rating is within `minimum_rating..=maximum_rating` and whose comment contains `content` (case insensitive, empty matches every rating).</summary>
public sealed record TitleGroupRatingSearchQuery
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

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

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
