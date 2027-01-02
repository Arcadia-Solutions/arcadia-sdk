namespace Arcadia.ApiClient;

public sealed record LinkTitleGroupsInMasterGroupRequest
{
    [JsonPropertyName("other_title_group_id")]
    public required int OtherTitleGroupId { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
