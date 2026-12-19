namespace Arcadia.ApiClient;

public sealed record DeleteEditionGroupQuery
{
    [JsonPropertyName("edition_group_id")]
    public required int EditionGroupId { get; init; }
}
