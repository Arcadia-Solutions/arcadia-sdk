namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupTagsLiteQuery
{
    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }
}
