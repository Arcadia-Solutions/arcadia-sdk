namespace Arcadia.ApiClient;

public sealed record DeleteTitleGroupQuery
{
    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
