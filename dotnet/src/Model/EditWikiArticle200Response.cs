namespace Arcadia.ApiClient;

public sealed record EditWikiArticle200Response
{
    [JsonPropertyName("data")]
    public required WikiArticle Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
