namespace Arcadia.ApiClient;

public sealed record SimilarWikiArticlesLink
{
    [JsonPropertyName("wiki_article_id_1")]
    public required long WikiArticleId1 { get; init; }

    [JsonPropertyName("wiki_article_id_2")]
    public required long WikiArticleId2 { get; init; }
}
