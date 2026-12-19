namespace Arcadia.ApiClient;

public sealed record MergeTitleGroupTagsRequest
{
    /// <summary>the tag that is merged away: its title groups and its names go to the target tag, and it ends up soft deleted</summary>
    [JsonPropertyName("source_tag_id")]
    public required int SourceTagId { get; init; }

    [JsonPropertyName("target_tag_id")]
    public required int TargetTagId { get; init; }
}
