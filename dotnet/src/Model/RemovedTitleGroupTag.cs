namespace Arcadia.ApiClient;

public sealed record RemovedTitleGroupTag
{
    [JsonPropertyName("tag_name")]
    public required string TagName { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
