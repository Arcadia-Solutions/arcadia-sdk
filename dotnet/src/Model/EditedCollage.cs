namespace Arcadia.ApiClient;

public sealed record EditedCollage
{
    [JsonPropertyName("category")]
    public required CollageCategory Category { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("tags")]
    public required List<string> Tags { get; init; }

    [JsonPropertyName("cover")]
    public string? Cover { get; init; }
}
