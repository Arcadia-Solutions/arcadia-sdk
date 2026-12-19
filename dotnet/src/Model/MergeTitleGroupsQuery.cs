namespace Arcadia.ApiClient;

public sealed record MergeTitleGroupsQuery
{
    [JsonPropertyName("source_title_group_id")]
    public required int SourceTitleGroupId { get; init; }

    [JsonPropertyName("target_title_group_id")]
    public required int TargetTitleGroupId { get; init; }
}
