namespace Arcadia.ApiClient;

public sealed record EmptyTitleGroupsResponse
{
    [JsonPropertyName("amount")]
    public required long Amount { get; init; }

    [JsonPropertyName("title_groups")]
    public required List<TitleGroupHierarchyLite> TitleGroups { get; init; }
}
