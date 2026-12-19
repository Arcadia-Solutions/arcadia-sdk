namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupTagsQuery
{
    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("order_by_column")]
    public required TitleGroupTagSearchOrderByColumn OrderByColumn { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    /// <summary>when true, the deleted tags are returned alongside the live ones</summary>
    [JsonPropertyName("show_deleted")]
    public required bool ShowDeleted { get; init; }
}
