namespace Arcadia.ApiClient;

public sealed record GetWikiArticle200Response
{
    [JsonPropertyName("data")]
    public required WikiArticleHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
