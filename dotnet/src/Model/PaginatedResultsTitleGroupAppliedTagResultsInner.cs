namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTitleGroupAppliedTagResultsInner
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLite CreatedBy { get; init; }

    [JsonPropertyName("tag_id")]
    public required int TagId { get; init; }

    [JsonPropertyName("tag_name")]
    public required string TagName { get; init; }

    /// <summary>`tags` holds every tag applied to the title group, `edition_groups` is always empty</summary>
    [JsonPropertyName("title_group")]
    public required TitleGroupHierarchyLite TitleGroup { get; init; }

    /// <summary>amount of tags applied by `created_by` on any title group, within the requested time range</summary>
    [JsonPropertyName("user_applied_tags_amount")]
    public required long UserAppliedTagsAmount { get; init; }
}
