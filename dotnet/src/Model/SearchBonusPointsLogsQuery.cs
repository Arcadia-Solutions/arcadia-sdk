namespace Arcadia.ApiClient;

public sealed record SearchBonusPointsLogsQuery
{
    [JsonPropertyName("actions")]
    public required string Actions { get; init; }

    [JsonPropertyName("from_date")]
    public required DateTimeOffset FromDate { get; init; }

    [JsonPropertyName("order_by_column")]
    public required BonusPointsLogOrderByColumn OrderByColumn { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("to_date")]
    public required DateTimeOffset ToDate { get; init; }

    /// <summary>user whose logs are searched. searching the logs of another user requires the see_foreign_bonus_points_logs permission</summary>
    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }
}
