namespace Arcadia.ApiClient;

public sealed record DeleteEmptyTitleGroupsRequest
{
    /// <summary>Only delete title groups created at or after this date</summary>
    [JsonPropertyName("created_after")]
    public DateTimeOffset? CreatedAfter { get; init; }

    /// <summary>Only delete title groups created strictly before this date</summary>
    [JsonPropertyName("created_before")]
    public DateTimeOffset? CreatedBefore { get; init; }

    /// <summary>Only delete these title groups among the empty ones, all of them if not given</summary>
    [JsonPropertyName("title_group_ids")]
    public List<int>? TitleGroupIds { get; init; }
}
