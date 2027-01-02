namespace Arcadia.ApiClient;

public sealed record RemoveTitleGroupFromMasterGroupRequest
{
    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
