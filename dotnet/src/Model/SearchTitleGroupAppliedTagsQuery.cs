namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupAppliedTagsQuery
{
    /// <summary>when true, only the tags applied by a user who did not create the title group are returned</summary>
    [JsonPropertyName("exclude_title_group_creator")]
    public required bool ExcludeTitleGroupCreator { get; init; }

    [JsonPropertyName("order_by_column")]
    public required TitleGroupAppliedTagOrderByColumn OrderByColumn { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("content_type")]
    public ContentType? ContentType { get; init; }

    /// <summary>exact name of the tag</summary>
    [JsonPropertyName("tag_name")]
    public string? TagName { get; init; }

    /// <summary>partial name of the title group</summary>
    [JsonPropertyName("title_group_name")]
    public string? TitleGroupName { get; init; }

    /// <summary>start of the time range used to compute `user_applied_tags_amount`, does not filter the results</summary>
    [JsonPropertyName("user_applied_tags_after")]
    public DateTimeOffset? UserAppliedTagsAfter { get; init; }

    /// <summary>end of the time range used to compute `user_applied_tags_amount`, does not filter the results</summary>
    [JsonPropertyName("user_applied_tags_before")]
    public DateTimeOffset? UserAppliedTagsBefore { get; init; }

    /// <summary>partial username of the user who applied the tag</summary>
    [JsonPropertyName("username")]
    public string? Username { get; init; }
}
