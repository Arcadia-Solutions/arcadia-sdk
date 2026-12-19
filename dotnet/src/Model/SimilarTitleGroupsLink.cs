namespace Arcadia.ApiClient;

public sealed record SimilarTitleGroupsLink
{
    [JsonPropertyName("group_1")]
    public required int Group1 { get; init; }

    [JsonPropertyName("group_2")]
    public required int Group2 { get; init; }

    [JsonPropertyName("note")]
    public string? Note { get; init; }
}
