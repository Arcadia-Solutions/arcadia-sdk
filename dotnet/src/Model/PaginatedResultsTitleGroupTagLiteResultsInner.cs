namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTitleGroupTagLiteResultsInner
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("synonyms")]
    public required List<string> Synonyms { get; init; }
}
