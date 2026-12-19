namespace Arcadia.ApiClient;

public sealed record DeleteForumThreadQuery
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }
}
