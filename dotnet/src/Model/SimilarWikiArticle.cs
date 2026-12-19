namespace Arcadia.ApiClient;

public sealed record SimilarWikiArticle
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("title")]
    public required string Title { get; init; }
}
