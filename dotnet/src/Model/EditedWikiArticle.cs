namespace Arcadia.ApiClient;

public sealed record EditedWikiArticle
{
    [JsonPropertyName("body")]
    public required string Body { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("title")]
    public required string Title { get; init; }
}
