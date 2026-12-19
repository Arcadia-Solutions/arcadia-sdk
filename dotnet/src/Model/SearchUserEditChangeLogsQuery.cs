namespace Arcadia.ApiClient;

public sealed record SearchUserEditChangeLogsQuery
{
    [JsonPropertyName("page")]
    public required long Page { get; init; }

    [JsonPropertyName("page_size")]
    public required long PageSize { get; init; }

    [JsonPropertyName("sort_by_column")]
    public required UserEditChangeLogSortByColumn SortByColumn { get; init; }

    [JsonPropertyName("sort_by_direction")]
    public required OrderByDirection SortByDirection { get; init; }

    [JsonPropertyName("item_type")]
    public string? ItemType { get; init; }

    [JsonPropertyName("user_id")]
    public int? UserId { get; init; }
}
