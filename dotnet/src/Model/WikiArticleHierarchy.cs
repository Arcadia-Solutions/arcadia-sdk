namespace Arcadia.ApiClient;

public sealed record WikiArticleHierarchy
{
    [JsonPropertyName("body")]
    public required string Body { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLite CreatedBy { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("similar_wiki_articles")]
    public required List<SimilarWikiArticle> SimilarWikiArticles { get; init; }

    [JsonPropertyName("title")]
    public required string Title { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("updated_by")]
    public required UserLite UpdatedBy { get; init; }
}
