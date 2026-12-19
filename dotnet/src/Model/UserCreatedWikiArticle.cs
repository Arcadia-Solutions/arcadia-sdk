namespace Arcadia.ApiClient;

public sealed record UserCreatedWikiArticle
{
    [JsonPropertyName("body")]
    public required string Body { get; init; }

    [JsonPropertyName("title")]
    public required string Title { get; init; }
}
