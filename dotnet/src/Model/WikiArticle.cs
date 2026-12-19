namespace Arcadia.ApiClient;

public sealed record WikiArticle
{
    [JsonPropertyName("body")]
    public required string Body { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("title")]
    public required string Title { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("updated_by_id")]
    public required int UpdatedById { get; init; }
}
