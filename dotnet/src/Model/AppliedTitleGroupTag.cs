namespace Arcadia.ApiClient;

public sealed record AppliedTitleGroupTag
{
    [JsonPropertyName("tag_id")]
    public required int TagId { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
