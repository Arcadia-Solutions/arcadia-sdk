namespace Arcadia.ApiClient;

public sealed record DeleteForumPostQuery
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }
}
