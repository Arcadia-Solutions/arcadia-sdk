namespace Arcadia.ApiClient;

public sealed record ForumCategoryLite
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }
}
