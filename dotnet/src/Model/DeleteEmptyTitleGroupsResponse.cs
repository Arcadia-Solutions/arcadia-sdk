namespace Arcadia.ApiClient;

public sealed record DeleteEmptyTitleGroupsResponse
{
    [JsonPropertyName("deleted_title_groups_amount")]
    public required long DeletedTitleGroupsAmount { get; init; }
}
