namespace Arcadia.ApiClient;

public sealed record SearchUnauthorizedAccessQuery
{
    [JsonPropertyName("from_date")]
    public required DateTimeOffset FromDate { get; init; }

    [JsonPropertyName("page")]
    public required long Page { get; init; }

    [JsonPropertyName("page_size")]
    public required long PageSize { get; init; }

    [JsonPropertyName("sort_by_column")]
    public required UnauthorizedAccessSortByColumn SortByColumn { get; init; }

    [JsonPropertyName("sort_by_direction")]
    public required OrderByDirection SortByDirection { get; init; }

    [JsonPropertyName("to_date")]
    public required DateTimeOffset ToDate { get; init; }

    [JsonPropertyName("permission")]
    public UserPermission? Permission { get; init; }

    [JsonPropertyName("user_id")]
    public int? UserId { get; init; }
}
